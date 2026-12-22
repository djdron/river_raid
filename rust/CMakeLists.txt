# The Rust programs in an IDE's project: CMake makes a Visual Studio solution, an Xcode project
# (or Makefiles, Ninja...) whose build runs cargo, and whose two programs start from the IDE
# under its debugger (F5, Cmd+R). The building is cargo's alone: Debug is `cargo build`, the
# other configurations `cargo build --release` (target/debug, target/release, as from a console).
#
#   cmake -S rust -B rust/build/vs -G "Visual Studio 17 2022"   # rust/build/vs/river_raid_rust.sln
#   cmake -S rust -B rust/build/xcode -G Xcode                   # rust/build/xcode/river_raid_rust.xcodeproj
#   cmake -S rust -B rust/build -DRR_ARGS="path/to/rom -stats"   # the programs' arguments
#
# Each crate is a project of its own with its files, to be seen and given breakpoints; the
# debuggers read cargo's own debug info (PDB on Windows' MSVC toolchain, DWARF elsewhere).
cmake_minimum_required(VERSION 3.21)
project(river_raid_rust NONE)

find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" "$ENV{USERPROFILE}/.cargo/bin" REQUIRED)
set(RR_ARGS "" CACHE STRING "The programs' arguments when started from the IDE (the ROM, options)")
set(RR_WORKING_DIR "${CMAKE_CURRENT_SOURCE_DIR}" CACHE PATH "The folder they are started in")

# Each crate a project of its own in the IDE, with its files (src/, build.rs, Cargo.toml), building
# nothing: to be seen and given breakpoints (a new file appears at the next build,
# CONFIGURE_DEPENDS); in the solution's folder "crates"
set_property(GLOBAL PROPERTY USE_FOLDERS ON)
file(GLOB RR_CRATES CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/*/Cargo.toml")
foreach(manifest IN LISTS RR_CRATES)
	get_filename_component(dir "${manifest}" DIRECTORY)
	get_filename_component(crate "${dir}" NAME)
	file(GLOB_RECURSE files CONFIGURE_DEPENDS "${dir}/src/*.rs")
	list(APPEND files "${manifest}")
	if(EXISTS "${dir}/build.rs")
		list(APPEND files "${dir}/build.rs")
	endif()
	foreach(f IN LISTS files)   # (the IDE's folders as the crate's)
		file(RELATIVE_PATH rel "${dir}" "${f}")
		get_filename_component(sub "${rel}" DIRECTORY)
		string(REPLACE "/" "\\" group "${sub}")
		source_group("${group}" FILES "${f}")
	endforeach()
	add_custom_target("${crate}" SOURCES ${files})
	set_target_properties("${crate}" PROPERTIES FOLDER crates)
endforeach()

# Debug: cargo's dev profile; the others: release (with debug info: Cargo.toml's profile.release)
set(RR_DEBUG "$<OR:$<CONFIG:Debug>,$<CONFIG:>>")
set(RR_PROFILE "$<IF:${RR_DEBUG},debug,release>")
add_custom_target(cargo ALL
	COMMAND "${CARGO}" build "$<$<NOT:${RR_DEBUG}>:--release>"
	WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
	COMMAND_EXPAND_LISTS
	USES_TERMINAL
	VERBATIM
	SOURCES "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml")

# The programs: targets that build nothing (cargo has), started by the IDE
separate_arguments(RR_ARGS_LIST NATIVE_COMMAND "${RR_ARGS}")
# (each with its main file in the IDE, the same file as in the crate river-raid)
set(RR_MAIN_river_raid "${CMAKE_CURRENT_SOURCE_DIR}/river-raid/src/river_raid.rs")
set(RR_MAIN_river_view "${CMAKE_CURRENT_SOURCE_DIR}/river-raid/src/river_view.rs")
foreach(program river_raid river_view)
	set(exe "${CMAKE_CURRENT_SOURCE_DIR}/target/${RR_PROFILE}/${program}${CMAKE_EXECUTABLE_SUFFIX}")
	# (Xcode's scheme runs Debug, its path without a generator expression)
	set(exe_debug "${CMAKE_CURRENT_SOURCE_DIR}/target/debug/${program}")
	add_custom_target(${program} SOURCES "${RR_MAIN_${program}}")
	add_dependencies(${program} cargo)
	set_target_properties(${program} PROPERTIES
		VS_DEBUGGER_COMMAND "${exe}"
		VS_DEBUGGER_COMMAND_ARGUMENTS "${RR_ARGS}"
		VS_DEBUGGER_WORKING_DIRECTORY "${RR_WORKING_DIR}"
		XCODE_GENERATE_SCHEME ON
		XCODE_SCHEME_EXECUTABLE "${exe_debug}"
		XCODE_SCHEME_ARGUMENTS "${RR_ARGS_LIST}"
		XCODE_SCHEME_WORKING_DIRECTORY "${RR_WORKING_DIR}")
endforeach()
set_property(DIRECTORY PROPERTY VS_STARTUP_PROJECT river_raid)
