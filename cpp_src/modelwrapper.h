// ModelWrapper.h
#pragma once
#ifdef _WIN32
#define EXPORT __declspec(dllexport)
#else
#define EXPORT
#endif

extern "C" {
    EXPORT int model_row_count(const void* model_ptr);
    EXPORT double model_get_data(const void* model_ptr, int row, int col);
}
