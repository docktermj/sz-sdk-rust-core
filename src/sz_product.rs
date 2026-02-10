use sz_sdk::{SzError, SzProduct};

/// Core (local C library) implementation of [`sz_sdk::SzProduct`].
pub struct SzProductCore {
    _instance_name: String,
    _settings: String,
    _verbose_logging: i64,
}

impl SzProductCore {
    pub fn new(instance_name: &str, settings: &str, verbose_logging: i64) -> Self {
        Self {
            _instance_name: instance_name.to_string(),
            _settings: settings.to_string(),
            _verbose_logging: verbose_logging,
        }
    }
}

impl SzProduct for SzProductCore {
    fn destroy(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn get_license(&self) -> Result<String, SzError> {
        todo!()
    }

    fn get_version(&self) -> Result<String, SzError> {
        todo!()
    }
}
