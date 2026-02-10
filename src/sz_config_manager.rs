use sz_sdk::{SzConfig, SzConfigManager, SzError};

/// Core (local C library) implementation of [`sz_sdk::SzConfigManager`].
pub struct SzConfigManagerCore {
    _instance_name: String,
    _settings: String,
    _verbose_logging: i64,
}

impl SzConfigManagerCore {
    pub fn new(instance_name: &str, settings: &str, verbose_logging: i64) -> Self {
        Self {
            _instance_name: instance_name.to_string(),
            _settings: settings.to_string(),
            _verbose_logging: verbose_logging,
        }
    }
}

impl SzConfigManager for SzConfigManagerCore {
    fn create_config_from_config_id(
        &self,
        _config_id: i64,
    ) -> Result<Box<dyn SzConfig>, SzError> {
        todo!()
    }

    fn create_config_from_string(
        &self,
        _config_definition: &str,
    ) -> Result<Box<dyn SzConfig>, SzError> {
        todo!()
    }

    fn create_config_from_template(&self) -> Result<Box<dyn SzConfig>, SzError> {
        todo!()
    }

    fn destroy(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn get_config_registry(&self) -> Result<String, SzError> {
        todo!()
    }

    fn get_default_config_id(&self) -> Result<i64, SzError> {
        todo!()
    }

    fn register_config(
        &mut self,
        _config_definition: &str,
        _config_comment: &str,
    ) -> Result<i64, SzError> {
        todo!()
    }

    fn replace_default_config_id(
        &mut self,
        _current_default_config_id: i64,
        _new_default_config_id: i64,
    ) -> Result<(), SzError> {
        todo!()
    }

    fn set_default_config(
        &mut self,
        _config_definition: &str,
        _config_comment: &str,
    ) -> Result<i64, SzError> {
        todo!()
    }

    fn set_default_config_id(&mut self, _config_id: i64) -> Result<(), SzError> {
        todo!()
    }
}
