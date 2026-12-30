cmake_minimum_required(VERSION 3.13)
project(runner LANGUAGES CXX)

add_executable(${BINARY_NAME}
  "desktop/accessible_windows.cc"
  "desktop/agon_cursor.cc"
  "desktop/computer_channel.cc"
  "desktop/computer_input.cc"
  "desktop/desktop_problem.cc"
  "desktop/desktop_surface.cc"
  "desktop/element_label.cc"
  "desktop/floating_window.cc"
  "desktop/installed_applications.cc"
  "desktop/key_press.cc"
  "desktop/main_screen.cc"
  "desktop/round_button.cc"
  "desktop/screen_elements.cc"
  "desktop/screen_picture.cc"
  "desktop/screen_window.cc"
  "desktop/window_channel.cc"
  "main.cc"
  "my_application.cc"
  "runner_presence_channel.cc"
  "tray_icon.cc"
  "${FLUTTER_MANAGED_DIR}/generated_plugin_registrant.cc"
)

apply_standard_settings(${BINARY_NAME})

add_definitions(-DAPPLICATION_ID="${APPLICATION_ID}")

target_link_libraries(${BINARY_NAME} PRIVATE flutter)
target_link_libraries(${BINARY_NAME} PRIVATE PkgConfig::GTK)
target_link_libraries(${BINARY_NAME} PRIVATE PkgConfig::APPINDICATOR)
target_link_libraries(${BINARY_NAME} PRIVATE PkgConfig::ATSPI)
target_link_libraries(${BINARY_NAME} PRIVATE PkgConfig::X11)

target_include_directories(${BINARY_NAME} PRIVATE "${CMAKE_SOURCE_DIR}")
