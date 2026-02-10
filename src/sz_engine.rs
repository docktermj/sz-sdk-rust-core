use sz_sdk::{SzEngine, SzError};

/// Core (local C library) implementation of [`sz_sdk::SzEngine`].
pub struct SzEngineCore {
    _instance_name: String,
    _settings: String,
    _config_id: i64,
    _verbose_logging: i64,
}

impl SzEngineCore {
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

impl SzEngine for SzEngineCore {
    fn add_record(
        &mut self,
        _data_source_code: &str,
        _record_id: &str,
        _record_definition: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn close_export_report(&mut self, _export_handle: usize) -> Result<(), SzError> {
        todo!()
    }

    fn count_redo_records(&self) -> Result<i64, SzError> {
        todo!()
    }

    fn delete_record(
        &mut self,
        _data_source_code: &str,
        _record_id: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn destroy(&mut self) -> Result<(), SzError> {
        todo!()
    }

    fn export_csv_entity_report(
        &mut self,
        _csv_column_list: &str,
        _flags: i64,
    ) -> Result<usize, SzError> {
        todo!()
    }

    fn export_json_entity_report(&mut self, _flags: i64) -> Result<usize, SzError> {
        todo!()
    }

    fn fetch_next(&self, _export_handle: usize) -> Result<String, SzError> {
        todo!()
    }

    fn find_interesting_entities_by_entity_id(
        &self,
        _entity_id: i64,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn find_interesting_entities_by_record_id(
        &self,
        _data_source_code: &str,
        _record_id: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn find_network_by_entity_id(
        &self,
        _entity_ids: &str,
        _max_degrees: i64,
        _build_out_degrees: i64,
        _build_out_max_entities: i64,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn find_network_by_record_id(
        &self,
        _record_keys: &str,
        _max_degrees: i64,
        _build_out_degrees: i64,
        _build_out_max_entities: i64,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn find_path_by_entity_id(
        &self,
        _start_entity_id: i64,
        _end_entity_id: i64,
        _max_degrees: i64,
        _avoid_entity_ids: &str,
        _required_data_sources: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    #[allow(clippy::too_many_arguments)]
    fn find_path_by_record_id(
        &self,
        _start_data_source_code: &str,
        _start_record_id: &str,
        _end_data_source_code: &str,
        _end_record_id: &str,
        _max_degrees: i64,
        _avoid_record_keys: &str,
        _required_data_sources: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn get_active_config_id(&self) -> Result<i64, SzError> {
        todo!()
    }

    fn get_entity_by_entity_id(&self, _entity_id: i64, _flags: i64) -> Result<String, SzError> {
        todo!()
    }

    fn get_entity_by_record_id(
        &self,
        _data_source_code: &str,
        _record_id: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn get_record(
        &self,
        _data_source_code: &str,
        _record_id: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn get_record_preview(
        &self,
        _record_definition: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn get_redo_record(&self) -> Result<String, SzError> {
        todo!()
    }

    fn get_stats(&self) -> Result<String, SzError> {
        todo!()
    }

    fn get_virtual_entity_by_record_id(
        &self,
        _record_keys: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn how_entity_by_entity_id(&self, _entity_id: i64, _flags: i64) -> Result<String, SzError> {
        todo!()
    }

    fn prime_engine(&self) -> Result<(), SzError> {
        todo!()
    }

    fn process_redo_record(
        &mut self,
        _redo_record: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn reevaluate_entity(&mut self, _entity_id: i64, _flags: i64) -> Result<String, SzError> {
        todo!()
    }

    fn reevaluate_record(
        &mut self,
        _data_source_code: &str,
        _record_id: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn search_by_attributes(
        &self,
        _attributes: &str,
        _search_profile: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn why_entities(
        &self,
        _entity_id1: i64,
        _entity_id2: i64,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn why_record_in_entity(
        &self,
        _data_source_code: &str,
        _record_id: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn why_records(
        &self,
        _data_source_code1: &str,
        _record_id1: &str,
        _data_source_code2: &str,
        _record_id2: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }

    fn why_search(
        &self,
        _attributes: &str,
        _entity_id: i64,
        _search_profile: &str,
        _flags: i64,
    ) -> Result<String, SzError> {
        todo!()
    }
}
