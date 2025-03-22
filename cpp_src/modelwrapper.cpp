#include "../../datamodel.h"
#include "modelwrapper.h"

extern "C" {
EXPORT double model_get_data(const void* model_ptr, int row, int col) {
    auto model = static_cast<const DataModel*>(model_ptr);
    QModelIndex idx = model->index(row, col);
    if (!idx.isValid()) { return 0.0; }
    return model->data(idx).toDouble();
}
EXPORT const char* model_get_string(const void* model_ptr, int row, int col) {
    auto model = static_cast<const DataModel*>(model_ptr);
    QModelIndex idx = model->index(row, col);
    if (!idx.isValid()) { return nullptr; }
    QByteArray byteData = model->data(idx).toString().toUtf8();
    char* result = new char[byteData.size() + 1];  // +1 for null终止符
    strcpy(result, byteData.constData());
    return result;  // 返回堆内存指针
}
EXPORT void free_char_ptr(const char* ptr) { delete[] ptr; }
EXPORT unsigned int model_row_count(const void* model_ptr) {
    auto model = static_cast<const DataModel*>(model_ptr);
    return model->rowCount();
}
EXPORT unsigned int model_col_count(const void* model_ptr) {
    auto model = static_cast<const DataModel*>(model_ptr);
    return model->columnCount();
}
EXPORT const char* vlookup(const void* model_ptr, const char* value,
                           int target_col_idx, int startRow, int startCol,
                           int endRow, int endCol, bool strict) {
    auto model = static_cast<const DataModel*>(model_ptr);
    QModelIndexList indexes;
    for (int row = startRow; row <= endRow; ++row) {
        for (int col = startCol; col <= endCol; ++col) {
            indexes.append(model->index(row, col));
        }
    }
    for (const QModelIndex& index : indexes) {
        if (strict) {
            if (model->data(index).toString() == value) {
                auto target = index.sibling(index.row(), target_col_idx);
                QByteArray byteData = model->data(target).toString().toUtf8();
                char* result =
                    new char[byteData.size() + 1];  // +1 for null终止符
                strcpy(result, byteData.constData());
                return result;  // 返回堆内存指针
            }
        } else {
            if (model->data(index).toString().contains(value)) {
                auto target = index.sibling(index.row(), target_col_idx);
                QByteArray byteData = model->data(target).toString().toUtf8();
                char* result =
                    new char[byteData.size() + 1];  // +1 for null终止符
                strcpy(result, byteData.constData());
                return result;  // 返回堆内存指针
            }
        }
    }
    return nullptr;
}
}
