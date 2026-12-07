#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;

#[test]
fn isolation_is_the_most_specific_the_probe_shows() {
    let host = IsolationProbe::default();
    assert_eq!(Isolation::of(&host), Isolation::Host);
    let vm = IsolationProbe {
        cpuinfo: "flags\t\t: fpu vme hypervisor lm".into(),
        ..host.clone()
    };
    assert_eq!(Isolation::of(&vm), Isolation::Vm);
    let wsl = IsolationProbe {
        proc_version: "Linux version 5.15 (Microsoft@Microsoft.com)".into(),
        ..vm.clone()
    };
    assert_eq!(Isolation::of(&wsl), Isolation::Wsl);
    let cgroup = IsolationProbe {
        cgroup: "0::/kubepods/besteffort/pod1".into(),
        ..wsl.clone()
    };
    assert_eq!(
        Isolation::of(&cgroup),
        Isolation::Container("kubernetes".into())
    );
    let docker = IsolationProbe {
        dockerenv: true,
        ..cgroup.clone()
    };
    assert_eq!(
        Isolation::of(&docker),
        Isolation::Container("docker".into())
    );
    let flatpak = IsolationProbe {
        flatpak: true,
        ..docker
    };
    assert_eq!(
        Isolation::of(&flatpak),
        Isolation::Sandbox("flatpak".into())
    );
    assert_eq!(
        Isolation::of(&IsolationProbe { snap: true, ..host }),
        Isolation::Sandbox("snap".into())
    );
}

#[test]
fn the_parsers_read_the_proc_and_etc_files() {
    assert_eq!(
        os_pretty_name("NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 26.04 LTS\"\n").as_deref(),
        Some("Ubuntu 26.04 LTS")
    );
    assert_eq!(os_pretty_name("NAME=x\n"), None);
    assert_eq!(
        cpu_model("processor\t: 0\nmodel name\t: AMD Ryzen 7\nmodel name\t: other\n").as_deref(),
        Some("AMD Ryzen 7")
    );
    assert!(!has_hypervisor("flags\t: fpu vme\n"));
    assert!(has_hypervisor("flags\t: fpu hypervisor\n"));
    assert_eq!(
        mem_total_mib("MemTotal:       16384000 kB\nMemFree: 1 kB\n"),
        Some(16000)
    );
    assert_eq!(mem_total_mib(""), None);
    assert_eq!(uid("Name:\tx\nUid:\t1000\t1000\t1000\t1000\n"), Some(1000));
}

#[test]
fn collect_finds_what_every_machine_has_and_the_text_leaves_out_the_unknown() {
    let info = DesktopInfo::collect();
    assert_eq!(info.arch, std::env::consts::ARCH);
    assert!(!info.version.is_empty());
    let text = info.to_markdown();
    assert!(text.starts_with("## This desktop"));
    assert!(text.contains("- isolation: "));
    assert!(text.contains("- handsfree: "));

    let mut bare = info;
    bare.os = None;
    bare.cpu_model = None;
    bare.user = None;
    bare.memory_mib = None;
    let text = bare.to_markdown();
    assert!(!text.contains("- os:") && !text.contains("- processor:") && !text.contains("- user:"));
    assert!(!text.contains("- memory:"));
}
