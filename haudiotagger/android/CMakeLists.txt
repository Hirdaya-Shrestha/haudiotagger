cmake_minimum_required(VERSION 3.10)

# Download the binaries from GitHub.
set(Version "3.2.1-dev.1")
set(LibPath "${CMAKE_CURRENT_SOURCE_DIR}/src/main/jniLibs")
set(ArchivePath "${CMAKE_CURRENT_SOURCE_DIR}/android.tar.gz")

if(NOT EXISTS ${ArchivePath})
  file(DOWNLOAD
    "https://github.com/Hirdaya-Shrestha/haudiotagger/releases/download/v${Version}/android.tar.gz"
    ${ArchivePath}
    TLS_VERIFY ON
  )
endif()

if(NOT EXISTS "${LibPath}/arm64-v8a/libhaudiotagger.so")
  file(MAKE_DIRECTORY ${LibPath})
  execute_process(
    COMMAND ${CMAKE_COMMAND} -E tar -xzf ${ArchivePath}
    WORKING_DIRECTORY ${LibPath}
  )
endif()
