//! What the server tells a client about the desktop it runs on: the operating system, the
//! processor, the user, the session and the isolation level (host, container, VM, sandbox). It is
//! read when the instructions resource is read, so it is never stale. Linux only for now: what
//! cannot be found is left out of the text.

use std::fmt::Write as _;
use std::path::Path;

/// How the server is cut off from the machine it runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Isolation {
    /// Directly on the machine.
    Host,
    /// In a container (docker, podman, lxc, kubernetes).
    Container(String),
    /// In a virtual machine: the processor says it runs under a hypervisor.
    Vm,
    /// In an application sandbox (flatpak, snap).
    Sandbox(String),
    /// Under Windows Subsystem for Linux.
    Wsl,
}

impl std::fmt::Display for Isolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Isolation::Host => f.write_str("host (not isolated)"),
            Isolation::Container(kind) => write!(f, "container ({kind})"),
            Isolation::Vm => f.write_str("virtual machine"),
            Isolation::Sandbox(kind) => write!(f, "sandbox ({kind})"),
            Isolation::Wsl => f.write_str("WSL"),
        }
    }
}

/// What the isolation is decided from: files and variables, read by [`DesktopInfo::collect`].
#[derive(Debug, Default, Clone)]
pub struct IsolationProbe {
    pub dockerenv: bool,
    pub containerenv: bool,
    pub cgroup: String,
    pub flatpak: bool,
    pub snap: bool,
    pub proc_version: String,
    pub cpuinfo: String,
}

impl Isolation {
    /// The most specific isolation the probe shows: a sandbox before a container before WSL
    /// before a VM before the host.
    #[must_use]
    pub fn of(p: &IsolationProbe) -> Self {
        if p.flatpak {
            return Isolation::Sandbox("flatpak".into());
        }
        if p.snap {
            return Isolation::Sandbox("snap".into());
        }
        if p.dockerenv {
            return Isolation::Container("docker".into());
        }
        if p.containerenv {
            return Isolation::Container("podman".into());
        }
        for (needle, kind) in [
            ("kubepods", "kubernetes"),
            ("docker", "docker"),
            ("lxc", "lxc"),
            ("libpod", "podman"),
        ] {
            if p.cgroup.contains(needle) {
                return Isolation::Container(kind.into());
            }
        }
        if p.proc_version.to_lowercase().contains("microsoft") {
            return Isolation::Wsl;
        }
        if has_hypervisor(&p.cpuinfo) {
            return Isolation::Vm;
        }
        Isolation::Host
    }
}

/// The `PRETTY_NAME` of an `os-release` file.
#[must_use]
pub fn os_pretty_name(os_release: &str) -> Option<String> {
    os_release
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map(|v| v.trim().trim_matches('"').to_string())
}

/// The first `model name` of `/proc/cpuinfo`.
#[must_use]
pub fn cpu_model(cpuinfo: &str) -> Option<String> {
    cpuinfo
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
}

/// Whether `/proc/cpuinfo` has the `hypervisor` flag, which a virtual machine's processor has.
#[must_use]
pub fn has_hypervisor(cpuinfo: &str) -> bool {
    cpuinfo
        .lines()
        .filter(|l| l.starts_with("flags"))
        .any(|l| l.split_whitespace().any(|f| f == "hypervisor"))
}

/// `MemTotal` of `/proc/meminfo`, in MiB.
#[must_use]
pub fn mem_total_mib(meminfo: &str) -> Option<u64> {
    let kib: u64 = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kib / 1024)
}

/// The real user id of `/proc/self/status`.
#[must_use]
pub fn uid(status: &str) -> Option<u32> {
    status
        .lines()
        .find_map(|l| l.strip_prefix("Uid:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// The facts about the desktop. Every one that cannot be found is `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopInfo {
    pub os: Option<String>,
    pub kernel: Option<String>,
    pub arch: &'static str,
    pub cpu_model: Option<String>,
    pub cpu_cores: Option<usize>,
    pub memory_mib: Option<u64>,
    pub user: Option<String>,
    pub uid: Option<u32>,
    pub session_type: Option<String>,
    pub desktop: Option<String>,
    pub display: Option<String>,
    pub wayland_display: Option<String>,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub isolation: Isolation,
    pub version: &'static str,
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

impl DesktopInfo {
    /// Reads the facts from this machine now.
    #[must_use]
    pub fn collect() -> Self {
        let cpuinfo = read("/proc/cpuinfo");
        let probe = IsolationProbe {
            dockerenv: Path::new("/.dockerenv").exists(),
            containerenv: Path::new("/run/.containerenv").exists(),
            cgroup: read("/proc/1/cgroup"),
            flatpak: Path::new("/.flatpak-info").exists(),
            snap: env("SNAP").is_some(),
            proc_version: read("/proc/version"),
            cpuinfo: cpuinfo.clone(),
        };
        let kernel = read("/proc/sys/kernel/osrelease");
        let timezone = read("/etc/timezone");
        Self {
            os: os_pretty_name(&read("/etc/os-release")),
            kernel: Some(kernel.trim().to_string()).filter(|k| !k.is_empty()),
            arch: std::env::consts::ARCH,
            cpu_model: cpu_model(&cpuinfo),
            cpu_cores: std::thread::available_parallelism().ok().map(Into::into),
            memory_mib: mem_total_mib(&read("/proc/meminfo")),
            user: env("USER").or_else(|| env("LOGNAME")),
            uid: uid(&read("/proc/self/status")),
            session_type: env("XDG_SESSION_TYPE"),
            desktop: env("XDG_CURRENT_DESKTOP"),
            display: env("DISPLAY"),
            wayland_display: env("WAYLAND_DISPLAY"),
            locale: env("LANG"),
            timezone: env("TZ")
                .or_else(|| Some(timezone.trim().to_string()).filter(|t| !t.is_empty())),
            isolation: Isolation::of(&probe),
            version: env!("CARGO_PKG_VERSION"),
        }
    }

    /// The facts as a Markdown section; what is unknown is left out.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let mut out = String::from("## This desktop\n\n");
        let mut line = |name: &str, value: Option<String>| {
            if let Some(v) = value {
                let _ = writeln!(out, "- {name}: {v}");
            }
        };
        line("isolation", Some(self.isolation.to_string()));
        line(
            "os",
            self.os.as_ref().map(|os| {
                format!(
                    "{os} ({} {})",
                    self.arch,
                    self.kernel.as_deref().unwrap_or("?")
                )
            }),
        );
        line(
            "processor",
            self.cpu_model.as_ref().map(|m| match self.cpu_cores {
                Some(n) => format!("{m}, {n} logical cores"),
                None => m.clone(),
            }),
        );
        line("memory", self.memory_mib.map(|m| format!("{m} MiB")));
        line(
            "user",
            self.user.as_ref().map(|u| match self.uid {
                Some(id) => format!("{u} (uid {id})"),
                None => u.clone(),
            }),
        );
        line("session", self.session_type.clone());
        line("desktop", self.desktop.clone());
        line("display", self.display.clone());
        line("wayland display", self.wayland_display.clone());
        line("locale", self.locale.clone());
        line("timezone", self.timezone.clone());
        line("handsfree", Some(self.version.to_string()));
        out
    }
}

#[cfg(test)]
#[path = "desktop_info_tests.rs"]
mod tests;
