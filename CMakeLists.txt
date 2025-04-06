cmake_minimum_required(VERSION 3.16)

project(modelwrapper VERSION 0.1 LANGUAGES CXX)

set(CMAKE_AUTOUIC ON)
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(QT NAMES Qt6 Qt5 REQUIRED COMPONENTS Widgets)
find_package(Qt${QT_VERSION_MAJOR} REQUIRED COMPONENTS Widgets)

add_library(modelwrapper SHARED cpp_src/modelwrapper.h cpp_src/modelwrapper.cpp)
target_include_directories(modelwrapper PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/../src/model)
target_link_libraries(modelwrapper PRIVATE Qt${QT_VERSION_MAJOR}::Widgets)
