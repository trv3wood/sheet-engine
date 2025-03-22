// ModelWrapper.h
#pragma once
#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT
#endif

extern "C" {
    EXPORT double model_get_data(const void* model_ptr, int row, int col);
    EXPORT unsigned int model_row_count(const void* model_ptr);
    EXPORT unsigned int model_col_count(const void* model_ptr);
}
