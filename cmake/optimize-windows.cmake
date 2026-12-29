# The cmake crate drops /O2 on Windows: https://github.com/rust-lang/cmake-rs/issues/240
if(MSVC)
  string(APPEND CMAKE_C_FLAGS_RELEASE " /O2 /DNDEBUG")
  string(APPEND CMAKE_CXX_FLAGS_RELEASE " /O2 /DNDEBUG")
endif()
