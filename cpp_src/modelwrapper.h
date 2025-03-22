// ModelWrapper.h
#pragma once
#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT
#endif

extern "C" {
EXPORT double model_get_data(const void* model_ptr, int row, int col);
EXPORT const char* model_get_string(const void* model_ptr, int row, int col);
EXPORT void free_char_ptr(const char* ptr);
EXPORT unsigned int model_row_count(const void* model_ptr);
EXPORT unsigned int model_col_count(const void* model_ptr);
EXPORT const char* vlookup(const void* model_ptr, const char* value,
                           int target_col_idx, int startRow, int startCol,
                           int endRow, int endCol, bool strict);
}
