//! Leitura das peças do PC para a aba Meu PC. As informações fixas (nome,
//! núcleos, pentes de memória) são lidas uma vez; o uso e a velocidade são
//! lidos a cada segundo numa linha de execução separada, só enquanto a aba
//! está aberta.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;
use windows_sys::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PdhAddEnglishCounterW, PdhCollectQueryData,
    PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows_sys::Win32::System::SystemInformation::{
    GetLogicalProcessorInformation, GetSystemFirmwareTable, GlobalMemoryStatusEx, MEMORYSTATUSEX,
    RelationCache, RelationProcessorCore, SYSTEM_LOGICAL_PROCESSOR_INFORMATION,
};

// ---------- informações fixas ----------

pub struct Processador {
    pub nome: String,
    pub nucleos: usize,
    pub threads: usize,
    /// Velocidade base, em MHz.
    pub base_mhz: u32,
    /// Cache total por nível, em KB.
    pub l2_kb: u32,
    pub l3_kb: u32,
}

pub struct Pente {
    /// Onde está encaixado, como "ChannelA-DIMM0".
    pub encaixe: String,
    pub tamanho_mb: u32,
    pub tipo: &'static str,
    /// Velocidade máxima do pente e a que está rodando, em MHz.
    pub velocidade: u32,
    pub configurada: u32,
    pub fabricante: String,
    pub modelo: String,
}

pub struct Info {
    pub processador: Processador,
    pub pentes: Vec<Pente>,
}

impl Info {
    pub fn ler() -> Self {
        Self {
            processador: ler_processador(),
            pentes: ler_pentes(),
        }
    }
}

fn ler_processador() -> Processador {
    let chave = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
        .ok();
    let nome = chave
        .as_ref()
        .and_then(|k| k.get_value::<String, _>("ProcessorNameString").ok())
        .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_else(|| "Processador".into());
    let base_mhz = chave
        .as_ref()
        .and_then(|k| k.get_value::<u32, _>("~MHz").ok())
        .unwrap_or(0);

    let (mut nucleos, mut threads, mut l2_kb, mut l3_kb) = (0, 0, 0, 0);
    let mut tamanho = 0u32;
    // SAFETY: primeiro pede o tamanho; depois lê num buffer alinhado desse tamanho.
    unsafe {
        GetLogicalProcessorInformation(std::ptr::null_mut(), &mut tamanho);
        let quantos = tamanho as usize / size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        let mut itens: Vec<SYSTEM_LOGICAL_PROCESSOR_INFORMATION> =
            vec![std::mem::zeroed(); quantos];
        if GetLogicalProcessorInformation(itens.as_mut_ptr(), &mut tamanho) != 0 {
            for item in
                &itens[..tamanho as usize / size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>()]
            {
                if item.Relationship == RelationProcessorCore {
                    nucleos += 1;
                    threads += item.ProcessorMask.count_ones() as usize;
                } else if item.Relationship == RelationCache {
                    let cache = item.Anonymous.Cache;
                    match cache.Level {
                        2 => l2_kb += cache.Size / 1024,
                        3 => l3_kb += cache.Size / 1024,
                        _ => {}
                    }
                }
            }
        }
    }
    Processador {
        nome,
        nucleos,
        threads,
        base_mhz,
        l2_kb,
        l3_kb,
    }
}

/// Pentes de memória, lidos da tabela SMBIOS da placa-mãe (tipo 17).
fn ler_pentes() -> Vec<Pente> {
    let assinatura = u32::from_be_bytes(*b"RSMB");
    // SAFETY: primeiro pede o tamanho; depois lê num buffer desse tamanho.
    let dados = unsafe {
        let tamanho = GetSystemFirmwareTable(assinatura, 0, std::ptr::null_mut(), 0);
        let mut dados = vec![0u8; tamanho as usize];
        if tamanho == 0
            || GetSystemFirmwareTable(assinatura, 0, dados.as_mut_ptr().cast(), tamanho) != tamanho
        {
            return Vec::new();
        }
        dados
    };
    // Cabeçalho de 8 bytes; depois, as estruturas uma atrás da outra.
    let mut pentes = Vec::new();
    let mut i = 8;
    while i + 4 <= dados.len() {
        let (tipo, tamanho_fixo) = (dados[i], dados[i + 1] as usize);
        if tipo == 127 || tamanho_fixo < 4 || i + tamanho_fixo > dados.len() {
            break; // fim da tabela
        }
        let fixo = &dados[i..i + tamanho_fixo];
        // Os textos vêm logo depois, separados por zero, terminando em dois zeros.
        let mut fim = i + tamanho_fixo;
        while fim + 1 < dados.len() && !(dados[fim] == 0 && dados[fim + 1] == 0) {
            fim += 1;
        }
        let textos: Vec<String> = dados[i + tamanho_fixo..fim]
            .split(|&b| b == 0)
            .map(|t| String::from_utf8_lossy(t).trim().to_owned())
            .collect();
        if tipo == 17 && tamanho_fixo >= 0x1B {
            if let Some(pente) = pente(fixo, &textos) {
                pentes.push(pente);
            }
        }
        i = fim + 2;
    }
    pentes
}

fn pente(fixo: &[u8], textos: &[String]) -> Option<Pente> {
    let u16_em = |o: usize| {
        fixo.get(o..o + 2)
            .map_or(0, |b| u16::from_le_bytes([b[0], b[1]]))
    };
    let u32_em = |o: usize| {
        fixo.get(o..o + 4)
            .map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let texto = |o: usize| {
        let n = *fixo.get(o)? as usize;
        textos.get(n.checked_sub(1)?).cloned()
    };
    let tamanho_mb = match u16_em(0x0C) {
        0 | 0xFFFF => return None, // encaixe vazio ou desconhecido
        0x7FFF => u32_em(0x1C),
        t if t & 0x8000 != 0 => u32::from(t & 0x7FFF) / 1024, // em KB
        t => u32::from(t),
    };
    let tipo = match fixo.get(0x12) {
        Some(0x18) => "DDR3",
        Some(0x1A) => "DDR4",
        Some(0x1D) => "LPDDR3",
        Some(0x1E) => "LPDDR4",
        Some(0x22) => "DDR5",
        Some(0x23) => "LPDDR5",
        _ => "",
    };
    let fabricante = texto(0x17).unwrap_or_default();
    Some(Pente {
        encaixe: texto(0x10).unwrap_or_default(),
        tamanho_mb,
        tipo,
        velocidade: u32::from(u16_em(0x15)),
        configurada: u32::from(u16_em(0x20)),
        fabricante: nome_fabricante(&fabricante).map_or(fabricante, str::to_owned),
        modelo: texto(0x1A).unwrap_or_default(),
    })
}

/// Muitas placas gravam o fabricante como código JEDEC (ex.: "04CB").
fn nome_fabricante(codigo: &str) -> Option<&'static str> {
    Some(match codigo.to_ascii_uppercase().as_str() {
        "04CB" | "CB04" => "ADATA",
        "802C" | "2C00" | "2C80" => "Micron",
        "80CE" | "CE00" | "CE80" => "Samsung",
        "80AD" | "AD00" | "AD80" => "SK Hynix",
        "0198" | "9801" => "Kingston",
        "029E" | "9E02" => "Corsair",
        "04CD" | "CD04" => "G.Skill",
        "859B" | "9B85" => "Crucial",
        _ => return None,
    })
}

// ---------- leitura ao vivo ----------

#[derive(Clone, Default)]
pub struct Leitura {
    /// Uso total do processador, em %.
    pub uso: f64,
    /// Velocidade atual média, em MHz.
    pub mhz: f64,
    /// (velocidade em MHz, uso em %) de cada thread, na ordem do Windows.
    pub threads: Vec<(f64, f64)>,
    pub memoria_total: u64,
    pub memoria_usada: u64,
    /// Placas NVIDIA, na ordem do driver.
    pub gpus: Vec<Gpu>,
    /// (placa de rede como o Windows chama nos contadores, bytes/s recebidos, enviados).
    pub rede: Vec<(String, f64, f64)>,
}

/// Lê o uso e a velocidade a cada segundo, enquanto `ativo` estiver ligado.
#[derive(Default)]
pub struct Monitor {
    leitura: Arc<Mutex<Option<Leitura>>>,
    ativo: Arc<AtomicBool>,
    iniciado: bool,
}

impl Monitor {
    pub fn leitura(&self) -> Option<Leitura> {
        self.leitura.lock().unwrap().clone()
    }

    /// Liga ou desliga a leitura. Na primeira vez, começa a linha de execução.
    pub fn ativar(&mut self, ativo: bool, ctx: &egui::Context, base_mhz: u32) {
        self.ativo.store(ativo, Ordering::Relaxed);
        if ativo && !self.iniciado {
            self.iniciado = true;
            let (leitura, ligado, ctx) = (self.leitura.clone(), self.ativo.clone(), ctx.clone());
            std::thread::spawn(move || medir(leitura, ligado, ctx, base_mhz));
        }
    }
}

fn medir(
    saida: Arc<Mutex<Option<Leitura>>>,
    ativo: Arc<AtomicBool>,
    ctx: egui::Context,
    base_mhz: u32,
) {
    let Some(contadores) = Contadores::abrir() else {
        return;
    };
    let nvml = Nvml::carregar();
    loop {
        if !ativo.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(300));
            continue;
        }
        contadores.coletar();
        std::thread::sleep(Duration::from_secs(1));
        contadores.coletar();
        let desempenho = contadores.valores(contadores.desempenho);
        let utilidade = contadores.valores(contadores.uso);
        let mhz = |p: f64| p * f64::from(base_mhz) / 100.0;
        let uso = |u: f64| u.clamp(0.0, 100.0);

        let mut leitura = Leitura::default();
        let mut threads: Vec<(u32, f64, f64)> = Vec::new();
        for (nome, p) in &desempenho {
            let u = utilidade
                .iter()
                .find(|(n, _)| n == nome)
                .map_or(0.0, |(_, u)| *u);
            match nome.split_once(',') {
                _ if nome == "_Total" => (leitura.mhz, leitura.uso) = (mhz(*p), uso(u)),
                Some((_, n)) => {
                    if let Ok(n) = n.parse() {
                        threads.push((n, mhz(*p), uso(u)));
                    }
                }
                None => {}
            }
        }
        threads.sort_by_key(|t| t.0);
        leitura.threads = threads.into_iter().map(|(_, m, u)| (m, u)).collect();

        let mut memoria: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        memoria.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: estrutura local com o tamanho preenchido.
        if unsafe { GlobalMemoryStatusEx(&mut memoria) } != 0 {
            leitura.memoria_total = memoria.ullTotalPhys;
            leitura.memoria_usada = memoria.ullTotalPhys - memoria.ullAvailPhys;
        }

        if let Some(nvml) = &nvml {
            leitura.gpus = nvml.ler();
        }
        if let (Some(rx), Some(tx)) = (contadores.recebidos, contadores.enviados) {
            let enviados = contadores.valores(tx);
            leitura.rede = contadores
                .valores(rx)
                .into_iter()
                .map(|(nome, r)| {
                    let e = enviados
                        .iter()
                        .find(|(n, _)| *n == nome)
                        .map_or(0.0, |(_, e)| *e);
                    (nome, r, e)
                })
                .collect();
        }

        *saida.lock().unwrap() = Some(leitura);
        ctx.request_repaint();
    }
}

/// Contadores de desempenho do Windows (os mesmos do Gerenciador de Tarefas).
struct Contadores {
    consulta: isize,
    desempenho: isize,
    uso: isize,
    recebidos: Option<isize>,
    enviados: Option<isize>,
}

fn largo(texto: &str) -> Vec<u16> {
    texto.encode_utf16().chain([0]).collect()
}

impl Contadores {
    fn abrir() -> Option<Self> {
        // SAFETY: os identificadores são preenchidos pelo Windows; os textos terminam em zero.
        unsafe {
            let mut consulta = std::mem::zeroed();
            if PdhOpenQueryW(std::ptr::null(), 0, &mut consulta) != 0 {
                return None;
            }
            let adicionar = |caminho: &str| {
                let mut contador = std::mem::zeroed();
                (PdhAddEnglishCounterW(consulta, largo(caminho).as_ptr(), 0, &mut contador) == 0)
                    .then_some(contador)
            };
            let desempenho = adicionar(r"\Processor Information(*)\% Processor Performance")?;
            let uso = adicionar(r"\Processor Information(*)\% Processor Utility")?;
            Some(Self {
                consulta: consulta as isize,
                desempenho: desempenho as isize,
                uso: uso as isize,
                recebidos: adicionar(r"\Network Interface(*)\Bytes Received/sec")
                    .map(|c| c as isize),
                enviados: adicionar(r"\Network Interface(*)\Bytes Sent/sec").map(|c| c as isize),
            })
        }
    }

    fn coletar(&self) {
        // SAFETY: consulta aberta em `abrir`.
        unsafe { PdhCollectQueryData(self.consulta as _) };
    }

    /// (nome da instância, valor) de todas as instâncias do contador.
    fn valores(&self, contador: isize) -> Vec<(String, f64)> {
        const MAIS_DADOS: u32 = 0x8000_07D2;
        let (mut bytes, mut quantos) = (0u32, 0u32);
        // SAFETY: primeiro pede o tamanho; depois lê num buffer alinhado desse tamanho.
        unsafe {
            let r = PdhGetFormattedCounterArrayW(
                contador as _,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut quantos,
                std::ptr::null_mut(),
            );
            if r as u32 != MAIS_DADOS {
                return Vec::new();
            }
            let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let mut buffer: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> =
                vec![std::mem::zeroed(); (bytes as usize).div_ceil(item)];
            if PdhGetFormattedCounterArrayW(
                contador as _,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut quantos,
                buffer.as_mut_ptr(),
            ) != 0
            {
                return Vec::new();
            }
            buffer[..quantos as usize]
                .iter()
                .map(|i| {
                    let mut fim = 0;
                    while *i.szName.add(fim) != 0 {
                        fim += 1;
                    }
                    let nome = String::from_utf16_lossy(std::slice::from_raw_parts(i.szName, fim));
                    (nome, i.FmtValue.Anonymous.doubleValue)
                })
                .collect()
        }
    }
}

// ---------- placa de vídeo NVIDIA ----------

#[derive(Clone, Default)]
pub struct Gpu {
    /// Em °C.
    pub temperatura: Option<u32>,
    /// Uso do chip, em %.
    pub uso: Option<u32>,
    /// Memória de vídeo usada e total, em bytes.
    pub memoria: Option<(u64, u64)>,
    /// Clock do chip e da memória, em MHz.
    pub clock: Option<u32>,
    pub clock_memoria: Option<u32>,
    /// Ventoinha, em %.
    pub ventoinha: Option<u32>,
    /// Consumo, em watts.
    pub watts: Option<f64>,
}

type Dispositivo = *mut std::ffi::c_void;
type FnInit = unsafe extern "C" fn() -> i32;
type FnContar = unsafe extern "C" fn(*mut u32) -> i32;
type FnPegar = unsafe extern "C" fn(u32, *mut Dispositivo) -> i32;
type FnU32 = unsafe extern "C" fn(Dispositivo, *mut u32) -> i32;
type FnU32Tipo = unsafe extern "C" fn(Dispositivo, u32, *mut u32) -> i32;
type FnUso = unsafe extern "C" fn(Dispositivo, *mut [u32; 2]) -> i32;
type FnMemoria = unsafe extern "C" fn(Dispositivo, *mut [u64; 3]) -> i32;

/// Biblioteca da NVIDIA que vem com o driver (nvml.dll). Carregada na hora;
/// em PCs sem placa NVIDIA, simplesmente não existe.
struct Nvml {
    contar: FnContar,
    pegar: FnPegar,
    temperatura: FnU32Tipo,
    uso: FnUso,
    memoria: FnMemoria,
    clock: FnU32Tipo,
    ventoinha: FnU32,
    consumo: FnU32,
}

impl Nvml {
    fn carregar() -> Option<Self> {
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        // SAFETY: as funções são da API pública da NVML, com as assinaturas da documentação.
        unsafe {
            let dll = LoadLibraryW(largo("nvml.dll").as_ptr());
            if dll.is_null() {
                return None;
            }
            macro_rules! funcao {
                ($nome:literal) => {
                    std::mem::transmute(GetProcAddress(dll, concat!($nome, "\0").as_ptr())?)
                };
            }
            let iniciar: FnInit = funcao!("nvmlInit_v2");
            if iniciar() != 0 {
                return None;
            }
            Some(Self {
                contar: funcao!("nvmlDeviceGetCount_v2"),
                pegar: funcao!("nvmlDeviceGetHandleByIndex_v2"),
                temperatura: funcao!("nvmlDeviceGetTemperature"),
                uso: funcao!("nvmlDeviceGetUtilizationRates"),
                memoria: funcao!("nvmlDeviceGetMemoryInfo"),
                clock: funcao!("nvmlDeviceGetClockInfo"),
                ventoinha: funcao!("nvmlDeviceGetFanSpeed"),
                consumo: funcao!("nvmlDeviceGetPowerUsage"),
            })
        }
    }

    fn ler(&self) -> Vec<Gpu> {
        let mut placas = Vec::new();
        // SAFETY: ponteiros para variáveis locais; o dispositivo vem da própria NVML.
        unsafe {
            let mut quantas = 0;
            if (self.contar)(&mut quantas) != 0 {
                return placas;
            }
            for i in 0..quantas {
                let mut d: Dispositivo = std::ptr::null_mut();
                if (self.pegar)(i, &mut d) != 0 {
                    continue;
                }
                let u32_de = |f: &dyn Fn(*mut u32) -> i32| {
                    let mut v = 0;
                    (f(&mut v) == 0).then_some(v)
                };
                let mut uso = [0u32; 2];
                let mut memoria = [0u64; 3]; // total, livre, usada
                placas.push(Gpu {
                    temperatura: u32_de(&|v| (self.temperatura)(d, 0, v)),
                    uso: ((self.uso)(d, &mut uso) == 0).then_some(uso[0]),
                    memoria: ((self.memoria)(d, &mut memoria) == 0)
                        .then_some((memoria[2], memoria[0])),
                    clock: u32_de(&|v| (self.clock)(d, 0, v)),
                    clock_memoria: u32_de(&|v| (self.clock)(d, 2, v)),
                    ventoinha: u32_de(&|v| (self.ventoinha)(d, v)),
                    watts: u32_de(&|v| (self.consumo)(d, v)).map(|mw| f64::from(mw) / 1000.0),
                });
            }
        }
        placas
    }
}

// ---------- discos, placa-mãe, vídeo e rede (lidos ao abrir a aba) ----------

#[derive(Default)]
pub struct Placa {
    pub fabricante: String,
    pub modelo: String,
    pub bios_fabricante: String,
    pub bios_versao: String,
    pub bios_data: String,
}

pub struct Video {
    pub nome: String,
    pub driver: String,
    pub resolucao: Option<(u32, u32, u32)>,
}

pub struct Particao {
    pub letra: String,
    pub rotulo: String,
    pub sistema: String,
    pub tamanho: u64,
    pub livre: u64,
}

pub struct Disco {
    pub numero: String,
    pub nome: String,
    /// SSD, HDD ou vazio quando o Windows não sabe.
    pub midia: String,
    pub barramento: String,
    pub tamanho: u64,
    pub temperatura: Option<u32>,
    /// Desgaste do SSD, em %.
    pub desgaste: Option<u32>,
    pub saude: String,
    pub horas_ligado: Option<u64>,
    pub particoes: Vec<Particao>,
}

pub struct Rede {
    pub nome: String,
    pub descricao: String,
    pub velocidade: String,
    pub conectada: bool,
}

#[derive(Default)]
pub struct Pecas {
    pub placa: Placa,
    pub videos: Vec<Video>,
    pub discos: Vec<Disco>,
    pub redes: Vec<Rede>,
}

/// Lê pelo PowerShell (as informações vêm do mesmo lugar do Gerenciador de
/// Dispositivos e do Gerenciamento de Disco). Leva um ou dois segundos.
pub fn ler_pecas() -> Pecas {
    use std::os::windows::process::CommandExt;
    const SEM_JANELA: u32 = 0x0800_0000;
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
$b = Get-CimInstance Win32_BaseBoard; $bi = Get-CimInstance Win32_BIOS
$data = if ($bi.ReleaseDate) { $bi.ReleaseDate.ToString('dd/MM/yyyy') }
"PLACA`t$($b.Manufacturer)`t$($b.Product)`t$($bi.Manufacturer)`t$($bi.SMBIOSBIOSVersion)`t$data"
Get-CimInstance Win32_VideoController | ForEach-Object { "VIDEO`t$($_.Name)`t$($_.DriverVersion)`t$($_.CurrentHorizontalResolution)`t$($_.CurrentVerticalResolution)`t$($_.CurrentRefreshRate)" }
Get-PhysicalDisk | ForEach-Object { $r = $_ | Get-StorageReliabilityCounter; "DISCO`t$($_.DeviceId)`t$($_.FriendlyName)`t$($_.MediaType)`t$($_.BusType)`t$($_.Size)`t$($r.Temperature)`t$($r.Wear)`t$($_.HealthStatus)`t$($r.PowerOnHours)" }
Get-Partition | Where-Object DriveLetter | ForEach-Object { $v = $_ | Get-Volume; "PARTICAO`t$($_.DiskNumber)`t$($_.DriveLetter)`t$($v.FileSystemLabel)`t$($v.FileSystem)`t$($v.Size)`t$($v.SizeRemaining)" }
Get-NetAdapter -Physical | ForEach-Object { "REDE`t$($_.Name)`t$($_.InterfaceDescription)`t$($_.LinkSpeed)`t$($_.Status)" }
"#;
    let saida = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .creation_flags(SEM_JANELA)
        .output();
    let Ok(saida) = saida else {
        return Pecas::default();
    };
    let texto = String::from_utf8_lossy(&saida.stdout);

    let mut pecas = Pecas::default();
    let mut particoes = Vec::new();
    for linha in texto.lines() {
        let c: Vec<&str> = linha
            .trim_end_matches('\r')
            .split('\t')
            .map(str::trim)
            .collect();
        let campo = |n: usize| c.get(n).copied().unwrap_or("").to_owned();
        let numero = |n: usize| c.get(n).and_then(|t| t.parse::<u64>().ok());
        match c[0] {
            "PLACA" => {
                pecas.placa = Placa {
                    fabricante: campo(1),
                    modelo: campo(2),
                    bios_fabricante: campo(3),
                    bios_versao: campo(4),
                    bios_data: campo(5),
                }
            }
            "VIDEO" => {
                let resolucao = match (numero(3), numero(4), numero(5)) {
                    (Some(l), Some(a), Some(hz)) => Some((l as u32, a as u32, hz as u32)),
                    _ => None,
                };
                pecas.videos.push(Video {
                    nome: campo(1),
                    driver: campo(2),
                    resolucao,
                });
            }
            "DISCO" => pecas.discos.push(Disco {
                numero: campo(1),
                nome: campo(2),
                midia: match campo(3).as_str() {
                    "SSD" => "SSD".into(),
                    "HDD" => "HD".into(),
                    _ => String::new(),
                },
                barramento: campo(4),
                tamanho: numero(5).unwrap_or(0),
                temperatura: numero(6).filter(|&t| t > 0).map(|t| t as u32),
                desgaste: numero(7).map(|d| d as u32),
                saude: match campo(8).as_str() {
                    "Healthy" => "Boa".into(),
                    "Warning" => "Atenção".into(),
                    "Unhealthy" => "Ruim".into(),
                    _ => String::new(),
                },
                horas_ligado: numero(9).filter(|&h| h > 0),
                particoes: Vec::new(),
            }),
            "PARTICAO" => particoes.push((
                campo(1),
                Particao {
                    letra: campo(2),
                    rotulo: campo(3),
                    sistema: campo(4),
                    tamanho: numero(5).unwrap_or(0),
                    livre: numero(6).unwrap_or(0),
                },
            )),
            "REDE" => pecas.redes.push(Rede {
                nome: campo(1),
                descricao: campo(2),
                velocidade: campo(3),
                conectada: campo(4) == "Up",
            }),
            _ => {}
        }
    }
    for (disco, particao) in particoes {
        if let Some(d) = pecas.discos.iter_mut().find(|d| d.numero == disco) {
            d.particoes.push(particao);
        }
    }
    pecas.discos.sort_by(|a, b| a.numero.cmp(&b.numero));
    pecas
}

/// Placas de vídeo virtuais (Parsec, área de trabalho remota etc.) ficam de fora.
pub fn video_virtual(nome: &str) -> bool {
    let nome = nome.to_ascii_lowercase();
    [
        "virtual",
        "parsec",
        "basic display",
        "remote",
        "mirror",
        "indirect",
    ]
    .iter()
    .any(|v| nome.contains(v))
}

/// O nome da placa de rede nos contadores troca alguns caracteres.
pub fn nome_contador_rede(descricao: &str) -> String {
    descricao
        .replace('(', "[")
        .replace(')', "]")
        .replace(['#', '/', '\\'], "_")
}
