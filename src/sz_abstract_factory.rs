use sz_sdk::{SzAbstractFactory, SzConfigManager, SzDiagnostic, SzEngine, SzError, SzProduct};

pub struct SzAbstractFactoryCore {}

impl SzAbstractFactory for SzAbstractFactoryCore {
    fn close(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn create_config_manager(&self) -> Result<Box<dyn SzConfigManager>, SzError> {
        todo!()
    }

    fn create_diagnostic(&self) -> Result<Box<dyn SzDiagnostic>, SzError> {
        todo!()
    }

    fn create_engine(&self) -> Result<Box<dyn SzEngine>, SzError> {
        todo!()
    }

    fn create_product(&self) -> Result<Box<dyn SzProduct>, SzError> {
        todo!()
    }

    fn reinitialize(&mut self, _config_id: i64) -> Result<(), SzError> {
        todo!()
    }
}
