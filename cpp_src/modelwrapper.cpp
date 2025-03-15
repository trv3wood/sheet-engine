#include "modelwrapper.h"
#include "../../datamodel.h"
extern "C" {
    EXPORT int model_row_count(const void* model_ptr) {
        auto model = static_cast<const DataModel*>(model_ptr);
        return model->rowCount();
    }
    EXPORT double model_get_data(const void* model_ptr, int row, int col) {
        auto model = static_cast<const DataModel*>(model_ptr);
        QModelIndex idx = model->index(row, col);
        // 注意：需要确保字符串内存有效（下文说明）
        return model->data(idx).toDouble();
    }
}
