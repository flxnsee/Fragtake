cmake_minimum_required(VERSION 3.25)
project(Fragtake LANGUAGES CXX)

include(CTest)
add_library(fragtake_core INTERFACE)
target_include_directories(fragtake_core INTERFACE engine/core)
target_compile_features(fragtake_core INTERFACE cxx_std_23)

if(BUILD_TESTING)
    add_executable(timeline_test tests/timeline.cpp)
    target_link_libraries(timeline_test PRIVATE fragtake_core)
    add_test(NAME timeline COMMAND timeline_test)
endif()
