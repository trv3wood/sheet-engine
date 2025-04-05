cmake_minimum_required(VERSION 3.16)

project(modelwrapper VERSION 0.1 LANGUAGES CXX)

set(CMAKE_AUTOUIC ON)
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(QT NAMES Qt6 Qt5 REQUIRED COMPONENTS Widgets Concurrent)
find_package(Qt${QT_VERSION_MAJOR} REQUIRED COMPONENTS Widgets Concurrent)

add_library(modelwrapper SHARED modelwrapper.h modelwrapper.cpp)
target_include_directories(modelwrapper PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/../../src)
target_link_libraries(modelwrapper PRIVATE Qt${QT_VERSION_MAJOR}::Widgets)
