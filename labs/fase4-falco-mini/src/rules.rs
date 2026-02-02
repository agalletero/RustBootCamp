use crate::bpf_monitor::KernelEvent;

pub struct RuleEngine {
    filter_path: Option<String>,
}

impl RuleEngine {
    pub fn new(filter: Option<String>) -> Self {
        Self { filter_path: filter }
    }

    pub fn matches(&self, event: &KernelEvent) -> bool {
        // Evitar loops
        if event.comm == "falco-mini" || event.comm == "falco-mini-w" {
            return false;
        }

        // Filtro de path simple (contains)
        if let Some(ref filter) = self.filter_path {
            if !event.filename.contains(filter) {
                return false;
            }
        }

        // Filtro de archivos sensibles por defecto
        let sensitive = [
            "/etc/shadow", "/etc/passwd", "/etc/hosts",
            "/etc/ssh", ".ssh/id_rsa", ".bashrc"
        ];
        sensitive.iter().any(|s| event.filename.contains(s))
    }
}
