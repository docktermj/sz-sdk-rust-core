use sz_sdk::{SzConfig, SzError};

pub struct SzConfigCore {}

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
