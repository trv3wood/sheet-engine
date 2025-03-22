#include "modelwrapper.h"
#include "../../datamodel.h"
extern "C" {
    EXPORT double model_get_data(const void* model_ptr, int row, int col) {
        auto model = static_cast<const DataModel*>(model_ptr);
        QModelIndex idx = model->index(row, col);
        if (!idx.isValid()) {
            return 0.0;
        }
        return model->data(idx).toDouble();
    }
    EXPORT unsigned int model_row_count(const void* model_ptr) {
        auto model = static_cast<const DataModel*>(model_ptr);
        return model->rowCount();
    }
    EXPORT unsigned int model_col_count(const void* model_ptr) {
        auto model = static_cast<const DataModel*>(model_ptr);
        return model->columnCount();
    }
}
