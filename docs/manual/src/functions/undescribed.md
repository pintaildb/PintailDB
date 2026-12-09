# Functions not yet described

These functions work, but have no description in the manual yet. Their signatures are below.

| Function | Signatures |
|---|---|
| ago | `ago(i)` |
| array_append | `array_append(arr, el)` |
| array_pop_back | `array_pop_back(arr)` |
| array_pop_front | `array_pop_front(arr)` |
| array_prepend | `array_prepend(el, arr)` |
| array_push_back | `array_push_back(arr, e)` |
| array_push_front | `array_push_front(arr, e)` |
| array_reverse | `array_reverse(l)` |
| array_to_json | `array_to_json() → JSON` |
| array_to_string | `array_to_string(arr, sep)` |
| array_to_string_comma_default | `array_to_string_comma_default(arr, sep)` |
| assert_true | `assert_true(condition)`<br>`assert_true(condition, message)` |
| col_description | `col_description(table_oid, column_number)` |
| current_catalog | `current_catalog()` |
| current_date | `current_date() → DATE` |
| current_role | `current_role()` |
| current_timestamp | `current_timestamp() → TIMESTAMP WITH TIME ZONE` |
| current_user | `current_user()` |
| date_add | `date_add(date, interval)` |
| days_in_month | `days_in_month(date)` |
| fdiv | `fdiv(x, y)` |
| format_pg_type | `format_pg_type(logical_type, type_name)` |
| format_type | `format_type(type_oid, typemod)` |
| from_json | `from_json(json VARCHAR, structure VARCHAR) → ANY`<br>`from_json(json JSON, structure VARCHAR) → ANY` |
| from_json_strict | `from_json_strict(json VARCHAR, structure VARCHAR) → ANY`<br>`from_json_strict(json JSON, structure VARCHAR) → ANY` |
| generate_subscripts | `generate_subscripts(arr, dim)` |
| geomean | `geomean(DOUBLE) → DOUBLE`<br>`geomean(x)` |
| geometric_mean | `geometric_mean(DOUBLE) → DOUBLE`<br>`geometric_mean(x)` |
| get_block_size | `get_block_size(db_name)` |
| has_any_column_privilege | `has_any_column_privilege(table, privilege)`<br>`has_any_column_privilege(user, table, privilege)` |
| has_column_privilege | `has_column_privilege(table, column, privilege)`<br>`has_column_privilege(user, table, column, privilege)` |
| has_database_privilege | `has_database_privilege(database, privilege)`<br>`has_database_privilege(user, database, privilege)` |
| has_foreign_data_wrapper_privilege | `has_foreign_data_wrapper_privilege(fdw, privilege)`<br>`has_foreign_data_wrapper_privilege(user, fdw, privilege)` |
| has_function_privilege | `has_function_privilege(function, privilege)`<br>`has_function_privilege(user, function, privilege)` |
| has_language_privilege | `has_language_privilege(language, privilege)`<br>`has_language_privilege(user, language, privilege)` |
| has_schema_privilege | `has_schema_privilege(schema, privilege)`<br>`has_schema_privilege(user, schema, privilege)` |
| has_sequence_privilege | `has_sequence_privilege(sequence, privilege)`<br>`has_sequence_privilege(user, sequence, privilege)` |
| has_server_privilege | `has_server_privilege(server, privilege)`<br>`has_server_privilege(user, server, privilege)` |
| has_table_privilege | `has_table_privilege(table, privilege)`<br>`has_table_privilege(user, table, privilege)` |
| has_tablespace_privilege | `has_tablespace_privilege(tablespace, privilege)`<br>`has_tablespace_privilege(user, tablespace, privilege)` |
| if | `if(a, b, c)` |
| inet_client_addr | `inet_client_addr()` |
| inet_client_port | `inet_client_port()` |
| inet_server_addr | `inet_server_addr()` |
| inet_server_port | `inet_server_port()` |
| json | `json(x NULL)` |
| json_array | `json_array() → JSON` |
| json_array_length | `json_array_length(json VARCHAR) → UBIGINT`<br>`json_array_length(json VARCHAR, path VARCHAR) → UBIGINT`<br>`json_array_length(json JSON) → UBIGINT`<br>`json_array_length(json JSON, path VARCHAR) → UBIGINT`<br>`json_array_length(json JSON, path VARCHAR[]) → UBIGINT[]`<br>`json_array_length(json VARCHAR, path VARCHAR[]) → UBIGINT[]` |
| json_contains | `json_contains(haystack VARCHAR, needle VARCHAR) → BOOLEAN`<br>`json_contains(haystack VARCHAR, needle JSON) → BOOLEAN`<br>`json_contains(haystack JSON, needle VARCHAR) → BOOLEAN`<br>`json_contains(haystack JSON, needle JSON) → BOOLEAN` |
| json_deep_merge | `json_deep_merge(json1 JSON, json2 JSON) → JSON` |
| json_deserialize_sql | `json_deserialize_sql(json JSON) → VARCHAR` |
| json_exists | `json_exists(json VARCHAR, path VARCHAR) → BOOLEAN`<br>`json_exists(json JSON, path VARCHAR[]) → BOOLEAN[]`<br>`json_exists(json JSON, path VARCHAR) → BOOLEAN`<br>`json_exists(json VARCHAR, path VARCHAR[]) → BOOLEAN[]` |
| json_extract | `json_extract(json VARCHAR, path VARCHAR[]) → JSON[]`<br>`json_extract(json VARCHAR, path VARCHAR) → JSON`<br>`json_extract(json VARCHAR, index BIGINT) → JSON`<br>`json_extract(json JSON, path VARCHAR) → JSON`<br>`json_extract(json JSON, index BIGINT) → JSON`<br>`json_extract(json JSON, path VARCHAR[]) → JSON[]` |
| json_extract_path | `json_extract_path(json JSON, index BIGINT) → JSON`<br>`json_extract_path(json VARCHAR, index BIGINT) → JSON`<br>`json_extract_path(json VARCHAR, path VARCHAR) → JSON`<br>`json_extract_path(json VARCHAR, path VARCHAR[]) → JSON[]`<br>`json_extract_path(json JSON, path VARCHAR) → JSON`<br>`json_extract_path(json JSON, path VARCHAR[]) → JSON[]` |
| json_extract_path_text | `json_extract_path_text(json VARCHAR, index BIGINT) → VARCHAR`<br>`json_extract_path_text(json VARCHAR, path VARCHAR) → VARCHAR`<br>`json_extract_path_text(json VARCHAR, path VARCHAR[]) → VARCHAR[]`<br>`json_extract_path_text(json JSON, index BIGINT) → VARCHAR`<br>`json_extract_path_text(json JSON, path VARCHAR) → VARCHAR`<br>`json_extract_path_text(json JSON, path VARCHAR[]) → VARCHAR[]` |
| json_extract_string | `json_extract_string(json JSON, path VARCHAR[]) → VARCHAR[]`<br>`json_extract_string(json VARCHAR, path VARCHAR[]) → VARCHAR[]`<br>`json_extract_string(json VARCHAR, index BIGINT) → VARCHAR`<br>`json_extract_string(json VARCHAR, path VARCHAR) → VARCHAR`<br>`json_extract_string(json JSON, index BIGINT) → VARCHAR`<br>`json_extract_string(json JSON, path VARCHAR) → VARCHAR` |
| json_group_array | `json_group_array(x NULL)` |
| json_group_object | `json_group_object(n NULL)` |
| json_group_structure | `json_group_structure(x NULL)` |
| json_insert | `json_insert(json JSON, path VARCHAR, value JSON) → JSON` |
| json_keys | `json_keys(json VARCHAR) → VARCHAR[]`<br>`json_keys(json VARCHAR, path VARCHAR) → VARCHAR[]`<br>`json_keys(json VARCHAR, path VARCHAR[]) → VARCHAR[][]`<br>`json_keys(json JSON) → VARCHAR[]`<br>`json_keys(json JSON, path VARCHAR) → VARCHAR[]`<br>`json_keys(json JSON, path VARCHAR[]) → VARCHAR[][]` |
| json_merge_patch | `json_merge_patch(json1 JSON, json2 JSON) → JSON` |
| json_merge_patch_diff | `json_merge_patch_diff(old JSON, new JSON) → JSON` |
| json_normalize | `json_normalize(json JSON) → VARCHAR` |
| json_object | `json_object() → JSON` |
| json_pretty | `json_pretty(json JSON) → VARCHAR` |
| json_quote | `json_quote() → JSON` |
| json_remove | `json_remove(json JSON, path VARCHAR) → JSON` |
| json_replace | `json_replace(json JSON, path VARCHAR, value JSON) → JSON` |
| json_serialize_plan | `json_serialize_plan(sql VARCHAR, skip_null BOOLEAN, skip_empty BOOLEAN, skip_default BOOLEAN, format BOOLEAN, optimize BOOLEAN) → JSON` |
| json_serialize_sql | `json_serialize_sql(sql VARCHAR, skip_null BOOLEAN, skip_empty BOOLEAN, skip_default BOOLEAN, format BOOLEAN) → JSON` |
| json_set | `json_set(json JSON, path VARCHAR, value JSON) → JSON` |
| json_strip_nulls | `json_strip_nulls(json JSON) → JSON` |
| json_structure | `json_structure(json JSON) → JSON`<br>`json_structure(json VARCHAR) → JSON` |
| json_transform | `json_transform(json JSON, structure VARCHAR) → ANY`<br>`json_transform(json VARCHAR, structure VARCHAR) → ANY` |
| json_transform_strict | `json_transform_strict(json JSON, structure VARCHAR) → ANY`<br>`json_transform_strict(json VARCHAR, structure VARCHAR) → ANY` |
| json_type | `json_type(json JSON, path VARCHAR[]) → VARCHAR[]`<br>`json_type(json VARCHAR) → VARCHAR`<br>`json_type(json VARCHAR, path VARCHAR) → VARCHAR`<br>`json_type(json VARCHAR, path VARCHAR[]) → VARCHAR[]`<br>`json_type(json JSON) → VARCHAR`<br>`json_type(json JSON, path VARCHAR) → VARCHAR` |
| json_valid | `json_valid(json VARCHAR) → BOOLEAN`<br>`json_valid(json JSON) → BOOLEAN` |
| json_value | `json_value(json VARCHAR, index BIGINT) → VARCHAR`<br>`json_value(json VARCHAR, path VARCHAR) → VARCHAR`<br>`json_value(json VARCHAR, path VARCHAR[]) → VARCHAR[]`<br>`json_value(json JSON, index BIGINT) → VARCHAR`<br>`json_value(json JSON, path VARCHAR) → VARCHAR`<br>`json_value(json JSON, path VARCHAR[]) → VARCHAR[]` |
| list_any_value | `list_any_value(l)` |
| list_append | `list_append(l, e)` |
| list_approx_count_distinct | `list_approx_count_distinct(l)` |
| list_avg | `list_avg(l)` |
| list_bit_and | `list_bit_and(l)` |
| list_bit_or | `list_bit_or(l)` |
| list_bit_xor | `list_bit_xor(l)` |
| list_bool_and | `list_bool_and(l)` |
| list_bool_or | `list_bool_or(l)` |
| list_count | `list_count(l)` |
| list_entropy | `list_entropy(l)` |
| list_first | `list_first(l)` |
| list_histogram | `list_histogram(l)` |
| list_kurtosis | `list_kurtosis(l)` |
| list_kurtosis_pop | `list_kurtosis_pop(l)` |
| list_last | `list_last(l)` |
| list_mad | `list_mad(l)` |
| list_max | `list_max(l)` |
| list_median | `list_median(l)` |
| list_min | `list_min(l)` |
| list_mode | `list_mode(l)` |
| list_prepend | `list_prepend(e, l)` |
| list_product | `list_product(l)` |
| list_reverse | `list_reverse(l)` |
| list_sem | `list_sem(l)` |
| list_skewness | `list_skewness(l)` |
| list_stddev_pop | `list_stddev_pop(l)` |
| list_stddev_samp | `list_stddev_samp(l)` |
| list_string_agg | `list_string_agg(l)` |
| list_sum | `list_sum(l)` |
| list_var_pop | `list_var_pop(l)` |
| list_var_samp | `list_var_samp(l)` |
| map_contains_entry | `map_contains_entry(map, key, value)` |
| map_contains_value | `map_contains_value(map, value)` |
| map_to_pg_oid | `map_to_pg_oid(type_name)` |
| map_type_id_to_pg_oid | `map_type_id_to_pg_oid(type_id)` |
| md5_number_lower | `md5_number_lower(param)` |
| md5_number_upper | `md5_number_upper(param)` |
| nullif | `nullif(a, b)` |
| obj_description | `obj_description(object_oid, catalog_name)` |
| pg_collation_is_visible | `pg_collation_is_visible(collation_oid)` |
| pg_conf_load_time | `pg_conf_load_time()` |
| pg_conversion_is_visible | `pg_conversion_is_visible(conversion_oid)` |
| pg_function_is_visible | `pg_function_is_visible(function_oid)` |
| pg_get_constraintdef | `pg_get_constraintdef(constraint_oid)`<br>`pg_get_constraintdef(constraint_oid, pretty_bool)` |
| pg_get_expr | `pg_get_expr(pg_node_tree, relation_oid)` |
| pg_get_viewdef | `pg_get_viewdef(oid)` |
| pg_has_role | `pg_has_role(user, role, privilege)`<br>`pg_has_role(role, privilege)` |
| pg_is_other_temp_schema | `pg_is_other_temp_schema(schema_id)` |
| pg_my_temp_schema | `pg_my_temp_schema()` |
| pg_opclass_is_visible | `pg_opclass_is_visible(opclass_oid)` |
| pg_operator_is_visible | `pg_operator_is_visible(operator_oid)` |
| pg_opfamily_is_visible | `pg_opfamily_is_visible(opclass_oid)` |
| pg_postmaster_start_time | `pg_postmaster_start_time()` |
| pg_size_pretty | `pg_size_pretty(bytes)` |
| pg_sleep | `pg_sleep(seconds)` |
| pg_table_is_visible | `pg_table_is_visible(table_oid)` |
| pg_ts_config_is_visible | `pg_ts_config_is_visible(config_oid)` |
| pg_ts_dict_is_visible | `pg_ts_dict_is_visible(dict_oid)` |
| pg_ts_parser_is_visible | `pg_ts_parser_is_visible(parser_oid)` |
| pg_ts_template_is_visible | `pg_ts_template_is_visible(template_oid)` |
| pg_type_is_visible | `pg_type_is_visible(type_oid)` |
| pg_typeof | `pg_typeof(expression)` |
| regexp_split_to_table | `regexp_split_to_table(text, pattern)` |
| row_to_json | `row_to_json() → JSON` |
| session_user | `session_user()` |
| shobj_description | `shobj_description(object_oid, catalog_name)` |
| split_part | `split_part(VARCHAR, VARCHAR, BIGINT) → VARCHAR`<br>`split_part(string, delimiter, position)` |
| st_asgeojson | `st_asgeojson(GEOMETRY) → JSON` |
| st_geomfromgeojson | `st_geomfromgeojson(JSON) → GEOMETRY` |
| to_json | `to_json() → JSON` |
| today | `today() → DATE` |
| user | `user()` |
| variant_bytes_to_variant | `variant_bytes_to_variant(blob BLOB) → VARIANT` |
| variant_group_array | `variant_group_array(x)` |
| variant_to_parquet_variant | `variant_to_parquet_variant(variant VARIANT) → ANY` |
| wavg | `wavg(value, weight)` |
| weighted_avg | `weighted_avg(value, weight)` |
