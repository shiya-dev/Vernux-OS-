cmake_minimum_required(VERSION 3.21)
project(VernuxShell VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)

find_package(Qt6 6.5 REQUIRED COMPONENTS Quick Network)

qt_standard_project_setup(REQUIRES 6.5)

qt_add_executable(vernux-shell
    src/main.cpp
    src/CoreStatus.cpp
    src/CoreStatus.h
)

qt_add_qml_module(vernux-shell
    URI Vernux.Shell
    VERSION 1.0
    QML_FILES
        qml/Main.qml
)

target_link_libraries(vernux-shell PRIVATE Qt6::Quick Qt6::Network)
