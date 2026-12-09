// pintail_extension.h: the C ABI of PintailDB's loadable extensions.
// Generated from crates/pintail-extension-abi/src/lib.rs by its tests; do not edit.
// The rules (who frees what, versions, threads) are in that file's documentation.

#ifndef PINTAIL_EXTENSION_H
#define PINTAIL_EXTENSION_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define PINTAIL_ABI_VERSION_MAJOR 1
#define PINTAIL_ABI_VERSION_MINOR 0
#define PINTAIL_ABI_VERSION ((PINTAIL_ABI_VERSION_MAJOR << 16) | PINTAIL_ABI_VERSION_MINOR)
#define PINTAIL_FOOTER_SIZE 512

#define PINTAIL_TYPE_INVALID 0
#define PINTAIL_TYPE_SQLNULL 1
#define PINTAIL_TYPE_ANY 3
#define PINTAIL_TYPE_BOOLEAN 10
#define PINTAIL_TYPE_TINYINT 11
#define PINTAIL_TYPE_SMALLINT 12
#define PINTAIL_TYPE_INTEGER 13
#define PINTAIL_TYPE_BIGINT 14
#define PINTAIL_TYPE_DATE 15
#define PINTAIL_TYPE_TIME 16
#define PINTAIL_TYPE_TIMESTAMP_S 17
#define PINTAIL_TYPE_TIMESTAMP_MS 18
#define PINTAIL_TYPE_TIMESTAMP 19
#define PINTAIL_TYPE_TIMESTAMP_NS 20
#define PINTAIL_TYPE_DECIMAL 21
#define PINTAIL_TYPE_FLOAT 22
#define PINTAIL_TYPE_DOUBLE 23
#define PINTAIL_TYPE_CHAR 24
#define PINTAIL_TYPE_VARCHAR 25
#define PINTAIL_TYPE_BLOB 26
#define PINTAIL_TYPE_INTERVAL 27
#define PINTAIL_TYPE_UTINYINT 28
#define PINTAIL_TYPE_USMALLINT 29
#define PINTAIL_TYPE_UINTEGER 30
#define PINTAIL_TYPE_UBIGINT 31
#define PINTAIL_TYPE_TIMESTAMP_TZ 32
#define PINTAIL_TYPE_TIMESTAMP_TZ_NS 33
#define PINTAIL_TYPE_TIME_TZ 34
#define PINTAIL_TYPE_TIME_NS 35
#define PINTAIL_TYPE_BIT 36
#define PINTAIL_TYPE_BIGNUM 39
#define PINTAIL_TYPE_UHUGEINT 49
#define PINTAIL_TYPE_HUGEINT 50
#define PINTAIL_TYPE_UUID 54
#define PINTAIL_TYPE_GEOMETRY 60
#define PINTAIL_TYPE_STRUCT 100
#define PINTAIL_TYPE_LIST 101
#define PINTAIL_TYPE_MAP 102
#define PINTAIL_TYPE_ENUM 104
#define PINTAIL_TYPE_UNION 107
#define PINTAIL_TYPE_ARRAY 108
#define PINTAIL_TYPE_VARIANT 109

#define PINTAIL_ERROR_INVALID 0
#define PINTAIL_ERROR_OUT_OF_RANGE 1
#define PINTAIL_ERROR_CONVERSION 2
#define PINTAIL_ERROR_UNKNOWN_TYPE 3
#define PINTAIL_ERROR_DECIMAL 4
#define PINTAIL_ERROR_MISMATCH_TYPE 5
#define PINTAIL_ERROR_DIVIDE_BY_ZERO 6
#define PINTAIL_ERROR_OBJECT_SIZE 7
#define PINTAIL_ERROR_INVALID_TYPE 8
#define PINTAIL_ERROR_SERIALIZATION 9
#define PINTAIL_ERROR_TRANSACTION 10
#define PINTAIL_ERROR_NOT_IMPLEMENTED 11
#define PINTAIL_ERROR_EXPRESSION 12
#define PINTAIL_ERROR_CATALOG 13
#define PINTAIL_ERROR_PARSER 14
#define PINTAIL_ERROR_PLANNER 15
#define PINTAIL_ERROR_SCHEDULER 16
#define PINTAIL_ERROR_EXECUTOR 17
#define PINTAIL_ERROR_CONSTRAINT 18
#define PINTAIL_ERROR_INDEX 19
#define PINTAIL_ERROR_STAT 20
#define PINTAIL_ERROR_CONNECTION 21
#define PINTAIL_ERROR_SYNTAX 22
#define PINTAIL_ERROR_SETTINGS 23
#define PINTAIL_ERROR_BINDER 24
#define PINTAIL_ERROR_OPTIMIZER 25
#define PINTAIL_ERROR_NULL_POINTER 26
#define PINTAIL_ERROR_IO 27
#define PINTAIL_ERROR_INTERRUPT 28
#define PINTAIL_ERROR_FATAL 29
#define PINTAIL_ERROR_INTERNAL 30
#define PINTAIL_ERROR_INVALID_INPUT 31
#define PINTAIL_ERROR_OUT_OF_MEMORY 32
#define PINTAIL_ERROR_PERMISSION 33
#define PINTAIL_ERROR_PARAMETER_NOT_RESOLVED 34
#define PINTAIL_ERROR_PARAMETER_NOT_ALLOWED 35
#define PINTAIL_ERROR_DEPENDENCY 36
#define PINTAIL_ERROR_HTTP 37
#define PINTAIL_ERROR_MISSING_EXTENSION 38
#define PINTAIL_ERROR_AUTOLOAD 39
#define PINTAIL_ERROR_SEQUENCE 40
#define PINTAIL_ERROR_INVALID_CONFIGURATION 41
#define PINTAIL_ERROR_DATA_CORRUPTION 42
#define PINTAIL_ERROR_RESOURCE_IN_USE 43

#define PINTAIL_SCALAR_SPECIAL_NULL_HANDLING 1
#define PINTAIL_SCALAR_VOLATILE 2

#define PINTAIL_TABLE_PROJECTION_PUSHDOWN 1

#define PINTAIL_SETTING_GLOBAL_DEFAULT 1

#define PINTAIL_REPLACEMENT_NONE 0
#define PINTAIL_REPLACEMENT_REPLACED 1
#define PINTAIL_REPLACEMENT_ERROR -1

#define PINTAIL_KEYWORD_UNRESERVED 1
#define PINTAIL_KEYWORD_RESERVED 2
#define PINTAIL_KEYWORD_TYPE_FUNC 4
#define PINTAIL_KEYWORD_COL_NAME 8
#define PINTAIL_KEYWORD_TYPE_NAME 16
#define PINTAIL_KEYWORD_BARE_LABEL 32

// a vector of the host: a column of values
typedef struct pintail_vector pintail_vector;
// what the bind of a table function gives: its columns and cardinality
typedef struct pintail_table_binding pintail_table_binding;
// what a replacement scan reads in place of a table
typedef struct pintail_replacement pintail_replacement;
// a file the host opened
typedef struct pintail_file pintail_file;
typedef struct pintail_str pintail_str;
typedef struct pintail_error pintail_error;
typedef struct pintail_type pintail_type;
typedef struct pintail_column pintail_column;
typedef struct pintail_chunk pintail_chunk;
typedef struct pintail_scalar_bind_input pintail_scalar_bind_input;
typedef struct pintail_scalar_function pintail_scalar_function;
typedef struct pintail_table_bind_input pintail_table_bind_input;
typedef struct pintail_table_function pintail_table_function;
typedef struct pintail_aggregate_function pintail_aggregate_function;
typedef struct pintail_copy_to_bind_input pintail_copy_to_bind_input;
typedef struct pintail_copy_function pintail_copy_function;
typedef struct pintail_replacement_scan pintail_replacement_scan;
typedef struct pintail_setting pintail_setting;
typedef struct pintail_extension_info pintail_extension_info;
typedef struct pintail_host_api pintail_host_api;

// UTF-8 text (or bytes) that the side that gives it keeps alive for as long as the call that takes it.
struct pintail_str {
    const uint8_t *ptr;
    uint64_t len;
};

// Where a function reports why it failed: it calls `set` with `context`, and the receiver copies the message.
struct pintail_error {
    void *context;
    void (*set)(void *context, uint32_t code, pintail_str message);
};

// A type. Its children, names and alias live as long as whatever handed it over says.
struct pintail_type {
    // a [`type_id`]
    uint32_t id;
    // DECIMAL: the width
    uint8_t width;
    // DECIMAL: the scale
    uint8_t scale;
    uint16_t reserved;
    // ARRAY: the number of elements
    uint64_t array_size;
    // LIST, ARRAY: 1; MAP: 2 (key and value); STRUCT, UNION: the members; ENUM: the values
    uint64_t child_count;
    // the types of the children (none for ENUM)
    const pintail_type *children;
    // STRUCT, UNION: the names of the members; ENUM: the values; else null
    const pintail_str *child_names;
    // the name of a type known by another name (`CREATE TYPE`); empty if none
    pintail_str alias;
};

// A view of a host vector, from [`HostApi::vector_view`]. A function that changes the vector (its strings, its
// list size) may move its buffers: take the view again after one.
struct pintail_column {
    // the vector
    pintail_vector *vector;
    // its type, which lives as long as the vector
    const pintail_type *type;
    // the rows in use: those of the chunk, or of a list's child the list size
    uint64_t count;
    // the rows there is room for
    uint64_t capacity;
    // the values, in the layout of [`layout`] for the type; null for a STRUCT
    void *data;
    // a bit per row, 1 for valid, in 64-bit words; null if every row is valid. Written through
    // [`HostApi::vector_set_null`], never directly
    const uint64_t *validity;
    // row `i` is at `data[sel[i]]`; null for row `i` at `data[i]`
    const uint32_t *sel;
};

// Rows of several columns.
struct pintail_chunk {
    // the rows; a table function's `next` sets it
    uint64_t count;
    // room for this many rows in each column
    uint64_t capacity;
    uint64_t column_count;
    pintail_vector *const *columns;
};

// What the bind of a scalar function sees.
struct pintail_scalar_bind_input {
    uint64_t size;
    uint64_t argument_count;
    // the types of the arguments, after their casts to the parameters
    const pintail_type *argument_types;
    // for each argument, a vector of one row with its value if it is a constant, else null
    pintail_vector *const *constants;
};

// A scalar function overload, for [`HostApi::register_scalar`]. The host copies what it needs; `data` is the
// extension's, given back to each callback, and freed by `destroy` once the host is done with the function.
struct pintail_scalar_function {
    uint64_t size;
    pintail_str name;
    uint64_t argument_count;
    const pintail_type *arguments;
    // the type of any number of arguments after `arguments`; null if none
    const pintail_type *varargs;
    const pintail_type *return_type;
    // [`scalar_flags`]
    uint64_t flags;
    void *data;
    // optional: binds a call, setting `*bound`, which `execute` gets and `destroy_bound` frees
    bool (*bind)(void *data, const pintail_scalar_bind_input *input, void **bound, const pintail_error *error);
    // the results of the rows of `arguments` into `result`, a flat vector with room for every row
    bool (*execute)(void *data, void *bound, const pintail_chunk *arguments, pintail_vector *result, const pintail_error *error);
    void (*destroy_bound)(void *data, void *bound);
    void (*destroy)(void *data);
};

// What the bind of a table function sees. Each value is a vector of one row.
struct pintail_table_bind_input {
    uint64_t size;
    uint64_t parameter_count;
    // the positional parameters, cast to the overload's types
    pintail_vector *const *parameters;
    uint64_t named_count;
    // the named parameters the call gives, cast to their types
    const pintail_str *named_names;
    pintail_vector *const *named_values;
    // for COPY FROM: the columns it reads into, which are to be the function's; else none
    uint64_t expected_count;
    const pintail_str *expected_names;
    const pintail_type *expected_types;
};

// A table function overload, for [`HostApi::register_table`].
struct pintail_table_function {
    uint64_t size;
    pintail_str name;
    uint64_t argument_count;
    const pintail_type *arguments;
    uint64_t named_count;
    const pintail_str *named_names;
    const pintail_type *named_types;
    // [`table_flags`]
    uint64_t flags;
    void *data;
    // adds the columns to `binding` and sets `*bound`
    bool (*bind)(void *data, const pintail_table_bind_input *input, pintail_table_binding *binding, void **bound, const pintail_error *error);
    // starts a scan of the columns `column_ids` (all of them without projection pushdown), setting `*run`
    bool (*init)(void *data, void *bound, const uint64_t *column_ids, uint64_t column_count, void **run, const pintail_error *error);
    // the next rows into `output`, setting its count; none when the scan is done
    bool (*next)(void *data, void *bound, void *run, pintail_chunk *output, const pintail_error *error);
    void (*destroy_run)(void *data, void *run);
    void (*destroy_bound)(void *data, void *bound);
    void (*destroy)(void *data);
};

// An aggregate function overload, for [`HostApi::register_aggregate`].
struct pintail_aggregate_function {
    uint64_t size;
    pintail_str name;
    uint64_t argument_count;
    const pintail_type *arguments;
    const pintail_type *return_type;
    void *data;
    // a new state of a group
    bool (*state_new)(void *data, void **state, const pintail_error *error);
    void (*state_destroy)(void *data, void *state);
    // adds the rows of `input` to the states: row `i` goes to `states[rows[i]]`
    bool (*update)(void *data, const pintail_chunk *input, void *const *states, uint64_t state_count, const uint64_t *rows, const pintail_error *error);
    // `sources[i]` into `targets[i]`
    bool (*combine)(void *data, void *const *sources, void *const *targets, uint64_t count, const pintail_error *error);
    // the result of `states[i]` into row `i` of `result`
    bool (*finalize)(void *data, void *const *states, uint64_t count, pintail_vector *result, const pintail_error *error);
    void (*destroy)(void *data);
};

// What the bind of a COPY TO sees: the columns, and the options of the COPY (without FORMAT) as written, each
// with its values (vectors of one row).
struct pintail_copy_to_bind_input {
    uint64_t size;
    uint64_t column_count;
    const pintail_str *names;
    const pintail_type *types;
    uint64_t option_count;
    const pintail_str *option_names;
    // how many values each option has
    const uint64_t *option_value_counts;
    // the values of all the options, one after the other
    pintail_vector *const *option_values;
};

// A copy function, for [`HostApi::register_copy`]: what `COPY ... (FORMAT name)` runs.
struct pintail_copy_function {
    uint64_t size;
    pintail_str name;
    void *data;
    // optional, with the rest of `to_*`: binds a COPY TO, setting `*bound`
    bool (*to_bind)(void *data, const pintail_copy_to_bind_input *input, void **bound, const pintail_error *error);
    // starts writing the file at `path`, setting `*sink`
    bool (*to_init)(void *data, void *bound, pintail_str path, void **sink, const pintail_error *error);
    bool (*to_sink)(void *data, void *bound, void *sink, const pintail_chunk *chunk, const pintail_error *error);
    // after the last rows
    bool (*to_finalize)(void *data, void *bound, void *sink, const pintail_error *error);
    void (*to_destroy_sink)(void *data, void *sink);
    void (*to_destroy_bound)(void *data, void *bound);
    // optional: the table function COPY FROM reads the file with (it gets the path as its parameter and the
    // columns of the table as the expected ones); the host registers it with the copy function, not by name
    const pintail_table_function *copy_from;
    void (*destroy)(void *data);
};

// A replacement scan, for [`HostApi::register_replacement_scan`]: what to read for a table name the catalog
// does not have.
struct pintail_replacement_scan {
    uint64_t size;
    void *data;
    // a [`replacement_result`]; with REPLACED it has called [`HostApi::replacement_set_function`]
    int32_t (*scan)(void *data, pintail_str table_name, pintail_replacement *replacement, const pintail_error *error);
    void (*destroy)(void *data);
};

// A setting, for [`HostApi::register_setting`]: `SET name = ...` and `current_setting('name')`.
struct pintail_setting {
    uint64_t size;
    pintail_str name;
    pintail_str description;
    // a vector of one row: the value the setting starts with, whose type is the setting's
    pintail_vector *default_value;
    // [`setting_flags`]
    uint64_t flags;
};

// What the host gives the entry point, and the extension fills in.
struct pintail_extension_info {
    // the host's size of this struct
    uint64_t size;
    // the host's, for the registering functions
    void *context;
    // where the entry point reports why it failed
    pintail_error error;
    // set by the extension: the ABI version it was built for
    uint32_t abi_version;
    uint32_t reserved;
    // set by the extension: its name and version, which live as long as the library
    pintail_str name;
    pintail_str version;
};

// The host's function table. It only grows at its end: check `size` (or `abi_version`) before calling a
// function a later minor version added. Valid for as long as the process runs.
struct pintail_host_api {
    uint64_t size;
    // the host's ABI version
    uint32_t abi_version;
    uint32_t reserved;
    // the host's platform and PintailDB version
    pintail_str platform;
    pintail_str host_version;
    bool (*register_scalar)(pintail_extension_info *info, const pintail_scalar_function *function);
    bool (*register_table)(pintail_extension_info *info, const pintail_table_function *function);
    bool (*register_aggregate)(pintail_extension_info *info, const pintail_aggregate_function *function);
    bool (*register_copy)(pintail_extension_info *info, const pintail_copy_function *function);
    bool (*register_replacement_scan)(pintail_extension_info *info, const pintail_replacement_scan *scan);
    bool (*register_setting)(pintail_extension_info *info, const pintail_setting *setting);
    // a flat vector of `capacity` rows, all valid; null for a type the host has no vectors of
    pintail_vector *(*vector_new)(const pintail_type *type, uint64_t capacity);
    // frees a vector from `vector_new`, `setting_get` or `file_glob`
    void (*vector_free)(pintail_vector *vector);
    // a view of the vector's data
    void (*vector_view)(pintail_vector *vector, pintail_column *view);
    // child `index` of a STRUCT or UNION (the tag is child 0 of a UNION), the child of a LIST, MAP or ARRAY;
    // it lives as long as the vector
    pintail_vector *(*vector_child)(pintail_vector *vector, uint64_t index);
    // makes row `row` NULL or valid (a NULL STRUCT or ARRAY row also makes its children's rows NULL)
    void (*vector_set_null)(pintail_vector *vector, uint64_t row, bool null);
    // copies `count` strings into rows `start..` of a VARCHAR, BLOB or BIT vector; a string with a null pointer
    // makes its row NULL, any other row valid
    void (*vector_set_strings)(pintail_vector *vector, uint64_t start, uint64_t count, const pintail_str *strings);
    // room for `capacity` rows in the child of a LIST or MAP
    void (*vector_list_reserve)(pintail_vector *vector, uint64_t capacity);
    // the rows of the child of a LIST or MAP in use
    void (*vector_list_set_size)(pintail_vector *vector, uint64_t size);
    // casts `count` rows of `source` into `target`, a vector of the type to cast to; with `try_cast` a row that
    // does not cast is NULL, else it is the error
    bool (*vector_cast)(pintail_vector *source, pintail_vector *target, uint64_t count, bool try_cast, const pintail_error *error);
    // adds a column to what a table function's bind gives
    void (*table_binding_add_column)(pintail_table_binding *binding, pintail_str name, const pintail_type *type);
    // how many rows the scan gives, and whether exactly
    void (*table_binding_set_cardinality)(pintail_table_binding *binding, uint64_t rows, bool exact);
    // what a replacement scan reads: the table function `name` with `parameters` (vectors of one row)
    void (*replacement_set_function)(pintail_replacement *replacement, pintail_str name, pintail_vector *const *parameters, uint64_t count);
    // the value of a setting for the query being bound, as a new vector of one row (freed with `vector_free`);
    // false with no error if there is no such setting
    bool (*setting_get)(pintail_str name, pintail_vector **value, const pintail_error *error);
    // [`keyword`] bits of a word: whether it is a keyword of PintailDB's SQL, and which kind
    uint32_t (*keyword_categories)(pintail_str word);
    // opens a file to read through the query's file system (local, http, s3, ...)
    bool (*file_open)(pintail_str path, pintail_file **file, const pintail_error *error);
    // the size of a file opened to read
    uint64_t (*file_size)(pintail_file *file);
    // reads up to `length` bytes from `offset`, setting how many it read (fewer only at the end)
    bool (*file_read_at)(pintail_file *file, uint64_t offset, uint8_t *buffer, uint64_t length, uint64_t *read, const pintail_error *error);
    // creates a file to write from its start (replacing one that is there)
    bool (*file_create)(pintail_str path, pintail_file **file, const pintail_error *error);
    // appends bytes to a file created to write
    bool (*file_write)(pintail_file *file, const uint8_t *bytes, uint64_t length, const pintail_error *error);
    // completes a file created to write (a remote file's upload)
    bool (*file_finish)(pintail_file *file, const pintail_error *error);
    // closes a file; one created to write and not finished is abandoned
    void (*file_close)(pintail_file *file);
    // the files a glob pattern names, as a new VARCHAR vector (freed with `vector_free`)
    bool (*file_glob)(pintail_str pattern, pintail_vector **files, const pintail_error *error);
    // whether something is at `path`, setting its size
    bool (*file_exists)(pintail_str path, uint64_t *size);
};

// The entry point a library exports.
bool pintail_extension_init(const pintail_host_api *host, pintail_extension_info *info);

#ifdef __cplusplus
}
#endif

#endif
