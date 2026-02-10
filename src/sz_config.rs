use sz_sdk::{SzConfig, SzError};

/// Core (local C library) implementation of [`sz_sdk::SzConfig`].
pub struct SzConfigCore {
    _config_handle: usize,
}

impl SzConfigCore {
    pub fn new(config_handle: usize) -> Self {
        Self {
            _config_handle: config_handle,
        }
    }
}

impl SzConfig for SzConfigCore {
    fn export_config(&self) -> Result<String, SzError> {
        todo!()
    }

    fn get_data_source_registry(&self) -> Result<String, SzError> {
        todo!()
    }

    fn register_data_source(&mut self, _data_source_code: &str) -> Result<String, SzError> {
        todo!()
    }

    fn unregister_data_source(&mut self, _data_source_code: &str) -> Result<(), SzError> {
        todo!()
    }
}
