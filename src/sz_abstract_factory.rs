use sz_sdk::{SzAbstractFactory, SzConfigManager, SzDiagnostic, SzEngine, SzError, SzProduct};

use crate::{SzConfigManagerCore, SzDiagnosticCore, SzEngineCore, SzProductCore};

/// Core (local C library) implementation of [`sz_sdk::SzAbstractFactory`].
///
/// Holds initialization parameters that are passed to each component
/// when it is created. All components share the same configuration.
pub struct SzAbstractFactoryCore {
    instance_name: String,
    settings: String,
    verbose_logging: i64,
    config_id: i64,
}

impl SzAbstractFactoryCore {
    /// Creates a new core factory with the given initialization parameters.
    ///
    /// # Arguments
    ///
    /// * `instance_name` — A name for this SDK instance, used in logging.
    /// * `settings` — A JSON string containing configuration parameters.
    /// * `verbose_logging` — Set to 1 to enable verbose logging, 0 to disable.
    /// * `config_id` — The configuration ID to use (0 for default).
    pub fn new(
        instance_name: &str,
        settings: &str,
        verbose_logging: i64,
        config_id: i64,
    ) -> Result<Self, SzError> {
        Ok(Self {
            instance_name: instance_name.to_string(),
            settings: settings.to_string(),
            verbose_logging,
            config_id,
        })
    }
}

impl SzAbstractFactory for SzAbstractFactoryCore {
    fn close(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn create_config_manager(&self) -> Result<Box<dyn SzConfigManager>, SzError> {
        Ok(Box::new(SzConfigManagerCore::new(
            &self.instance_name,
            &self.settings,
            self.verbose_logging,
        )))
    }

    fn create_diagnostic(&self) -> Result<Box<dyn SzDiagnostic>, SzError> {
        Ok(Box::new(SzDiagnosticCore::new(
            &self.instance_name,
            &self.settings,
            self.config_id,
            self.verbose_logging,
        )))
    }

    fn create_engine(&self) -> Result<Box<dyn SzEngine>, SzError> {
        Ok(Box::new(SzEngineCore::new(
            &self.instance_name,
            &self.settings,
            self.config_id,
            self.verbose_logging,
        )))
    }

    fn create_product(&self) -> Result<Box<dyn SzProduct>, SzError> {
        Ok(Box::new(SzProductCore::new(
            &self.instance_name,
            &self.settings,
            self.verbose_logging,
        )))
    }

    fn reinitialize(&mut self, _config_id: i64) -> Result<(), SzError> {
        todo!()
    }
}
