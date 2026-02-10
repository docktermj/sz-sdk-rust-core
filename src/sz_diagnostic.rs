use sz_sdk::{SzDiagnostic, SzError};

/// Core (local C library) implementation of [`sz_sdk::SzDiagnostic`].
pub struct SzDiagnosticCore {
    _instance_name: String,
    _settings: String,
    _config_id: i64,
    _verbose_logging: i64,
}

impl SzDiagnosticCore {
    pub fn new(
        instance_name: &str,
        settings: &str,
        config_id: i64,
        verbose_logging: i64,
    ) -> Self {
        Self {
            _instance_name: instance_name.to_string(),
            _settings: settings.to_string(),
            _config_id: config_id,
            _verbose_logging: verbose_logging,
        }
    }
}

impl SzDiagnostic for SzDiagnosticCore {
    fn check_repository_performance(&self, _seconds_to_run: i32) -> Result<String, SzError> {
        todo!()
    }

    fn destroy(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn get_feature(&self, _feature_id: i64) -> Result<String, SzError> {
        todo!()
    }

    fn get_repository_info(&self) -> Result<String, SzError> {
        todo!()
    }

    fn purge_repository(&mut self) -> Result<(), SzError> {
        todo!()
    }
}
