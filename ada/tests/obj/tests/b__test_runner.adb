pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_runner.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_runner.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E011 : Short_Integer; pragma Import (Ada, E011, "ada__exceptions_E");
   E015 : Short_Integer; pragma Import (Ada, E015, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E252 : Short_Integer; pragma Import (Ada, E252, "ada__assertions_E");
   E105 : Short_Integer; pragma Import (Ada, E105, "ada__strings__utf_encoding_E");
   E113 : Short_Integer; pragma Import (Ada, E113, "ada__tags_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__text_buffers_E");
   E193 : Short_Integer; pragma Import (Ada, E193, "gnat_E");
   E125 : Short_Integer; pragma Import (Ada, E125, "ada__streams_E");
   E142 : Short_Integer; pragma Import (Ada, E142, "system__file_control_block_E");
   E141 : Short_Integer; pragma Import (Ada, E141, "system__finalization_root_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "ada__finalization_E");
   E138 : Short_Integer; pragma Import (Ada, E138, "system__file_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__storage_pools_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__finalization_masters_E");
   E261 : Short_Integer; pragma Import (Ada, E261, "system__storage_pools__subpools_E");
   E230 : Short_Integer; pragma Import (Ada, E230, "ada__strings__unbounded_E");
   E178 : Short_Integer; pragma Import (Ada, E178, "ada__calendar_E");
   E134 : Short_Integer; pragma Import (Ada, E134, "ada__text_io_E");
   E190 : Short_Integer; pragma Import (Ada, E190, "system__pool_global_E");
   E237 : Short_Integer; pragma Import (Ada, E237, "system__regexp_E");
   E224 : Short_Integer; pragma Import (Ada, E224, "ada__directories_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__memory_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "aunit__memory__utils_E");
   E165 : Short_Integer; pragma Import (Ada, E165, "ada_containers__aunit_lists_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "aunit__tests_E");
   E172 : Short_Integer; pragma Import (Ada, E172, "aunit__time_measure_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "aunit__test_results_E");
   E163 : Short_Integer; pragma Import (Ada, E163, "aunit__assertions_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "aunit__test_filters_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "aunit__simple_test_cases_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "aunit__reporter_E");
   E206 : Short_Integer; pragma Import (Ada, E206, "aunit__reporter__text_E");
   E278 : Short_Integer; pragma Import (Ada, E278, "aunit__test_cases_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__test_suites_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__run_E");
   E254 : Short_Integer; pragma Import (Ada, E254, "ricemath_orbit__float_ops_E");
   E246 : Short_Integer; pragma Import (Ada, E246, "fixture_reader_E");
   E267 : Short_Integer; pragma Import (Ada, E267, "replay_E");
   E269 : Short_Integer; pragma Import (Ada, E269, "ricemath_orbit__anomaly_E");
   E244 : Short_Integer; pragma Import (Ada, E244, "anomaly_replay_E");
   E297 : Short_Integer; pragma Import (Ada, E297, "ricemath_orbit__kepler_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "ricemath_orbit__stumpff_E");
   E295 : Short_Integer; pragma Import (Ada, E295, "ricemath_orbit__j2_E");
   E299 : Short_Integer; pragma Import (Ada, E299, "ricemath_orbit__maneuver_E");
   E293 : Short_Integer; pragma Import (Ada, E293, "orbit_replay_E");
   E285 : Short_Integer; pragma Import (Ada, E285, "ricemath_orbit__vector_E");
   E307 : Short_Integer; pragma Import (Ada, E307, "ricemath_orbit__classical_E");
   E309 : Short_Integer; pragma Import (Ada, E309, "part5_replay_E");
   E305 : Short_Integer; pragma Import (Ada, E305, "ricemath_orbit__equinoctial_E");
   E303 : Short_Integer; pragma Import (Ada, E303, "equinoctial_checks_E");
   E282 : Short_Integer; pragma Import (Ada, E282, "ricemath_orbit__lambert_E");
   E312 : Short_Integer; pragma Import (Ada, E312, "ricemath_orbit__propagate_E");
   E218 : Short_Integer; pragma Import (Ada, E218, "ricemath_orbit_anomaly_tests_E");
   E280 : Short_Integer; pragma Import (Ada, E280, "ricemath_orbit_lambert_tests_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_orbit_part4_tests_E");
   E301 : Short_Integer; pragma Import (Ada, E301, "ricemath_orbit_part5_tests_E");
   E314 : Short_Integer; pragma Import (Ada, E314, "ricemath_orbit_tests_E");
   E216 : Short_Integer; pragma Import (Ada, E216, "ricemath_orbit_suite_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      declare
         procedure F1;
         pragma Import (Ada, F1, "ricemath_orbit_suite__finalize_body");
      begin
         E216 := E216 - 1;
         F1;
      end;
      declare
         procedure F2;
         pragma Import (Ada, F2, "ricemath_orbit_tests__finalize_body");
      begin
         E314 := E314 - 1;
         F2;
      end;
      declare
         procedure F3;
         pragma Import (Ada, F3, "ricemath_orbit_tests__finalize_spec");
      begin
         F3;
      end;
      declare
         procedure F4;
         pragma Import (Ada, F4, "ricemath_orbit_part5_tests__finalize_body");
      begin
         E301 := E301 - 1;
         F4;
      end;
      declare
         procedure F5;
         pragma Import (Ada, F5, "ricemath_orbit_part5_tests__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "ricemath_orbit_part4_tests__finalize_body");
      begin
         E289 := E289 - 1;
         F6;
      end;
      declare
         procedure F7;
         pragma Import (Ada, F7, "ricemath_orbit_part4_tests__finalize_spec");
      begin
         F7;
      end;
      declare
         procedure F8;
         pragma Import (Ada, F8, "ricemath_orbit_lambert_tests__finalize_body");
      begin
         E280 := E280 - 1;
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "ricemath_orbit_lambert_tests__finalize_spec");
      begin
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "ricemath_orbit_anomaly_tests__finalize_body");
      begin
         E218 := E218 - 1;
         F10;
      end;
      declare
         procedure F11;
         pragma Import (Ada, F11, "ricemath_orbit_anomaly_tests__finalize_spec");
      begin
         F11;
      end;
      E246 := E246 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "fixture_reader__finalize_spec");
      begin
         F12;
      end;
      E214 := E214 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__test_suites__finalize_spec");
      begin
         F13;
      end;
      E278 := E278 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__test_cases__finalize_spec");
      begin
         F14;
      end;
      E206 := E206 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "aunit__reporter__text__finalize_spec");
      begin
         F15;
      end;
      E159 := E159 - 1;
      E161 := E161 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "aunit__simple_test_cases__finalize_spec");
      begin
         F16;
      end;
      declare
         procedure F17;
         pragma Import (Ada, F17, "aunit__test_filters__finalize_spec");
      begin
         F17;
      end;
      E163 := E163 - 1;
      declare
         procedure F18;
         pragma Import (Ada, F18, "aunit__assertions__finalize_spec");
      begin
         F18;
      end;
      E170 := E170 - 1;
      declare
         procedure F19;
         pragma Import (Ada, F19, "aunit__test_results__finalize_spec");
      begin
         F19;
      end;
      declare
         procedure F20;
         pragma Import (Ada, F20, "aunit__tests__finalize_spec");
      begin
         E184 := E184 - 1;
         F20;
      end;
      declare
         procedure F21;
         pragma Import (Ada, F21, "ada__directories__finalize_body");
      begin
         E224 := E224 - 1;
         F21;
      end;
      declare
         procedure F22;
         pragma Import (Ada, F22, "ada__directories__finalize_spec");
      begin
         F22;
      end;
      E237 := E237 - 1;
      declare
         procedure F23;
         pragma Import (Ada, F23, "system__regexp__finalize_spec");
      begin
         F23;
      end;
      E190 := E190 - 1;
      declare
         procedure F24;
         pragma Import (Ada, F24, "system__pool_global__finalize_spec");
      begin
         F24;
      end;
      E134 := E134 - 1;
      declare
         procedure F25;
         pragma Import (Ada, F25, "ada__text_io__finalize_spec");
      begin
         F25;
      end;
      E230 := E230 - 1;
      declare
         procedure F26;
         pragma Import (Ada, F26, "ada__strings__unbounded__finalize_spec");
      begin
         F26;
      end;
      E261 := E261 - 1;
      declare
         procedure F27;
         pragma Import (Ada, F27, "system__storage_pools__subpools__finalize_spec");
      begin
         F27;
      end;
      E186 := E186 - 1;
      declare
         procedure F28;
         pragma Import (Ada, F28, "system__finalization_masters__finalize_spec");
      begin
         F28;
      end;
      declare
         procedure F29;
         pragma Import (Ada, F29, "system__file_io__finalize_body");
      begin
         E138 := E138 - 1;
         F29;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E024 := E024 + 1;
      Ada.Containers'Elab_Spec;
      E040 := E040 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E068 := E068 + 1;
      Ada.Numerics'Elab_Spec;
      E031 := E031 + 1;
      Ada.Strings'Elab_Spec;
      E055 := E055 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E057 := E057 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E060 := E060 + 1;
      Interfaces.C'Elab_Spec;
      E045 := E045 + 1;
      System.Exceptions'Elab_Spec;
      E025 := E025 + 1;
      System.Object_Reader'Elab_Spec;
      E084 := E084 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E050 := E050 + 1;
      System.Os_Lib'Elab_Body;
      E073 := E073 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E017 := E017 + 1;
      E015 := E015 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E039 := E039 + 1;
      E011 := E011 + 1;
      Ada.Assertions'Elab_Spec;
      E252 := E252 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E105 := E105 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E113 := E113 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E103 := E103 + 1;
      Gnat'Elab_Spec;
      E193 := E193 + 1;
      Ada.Streams'Elab_Spec;
      E125 := E125 + 1;
      System.File_Control_Block'Elab_Spec;
      E142 := E142 + 1;
      System.Finalization_Root'Elab_Spec;
      E141 := E141 + 1;
      Ada.Finalization'Elab_Spec;
      E139 := E139 + 1;
      System.File_Io'Elab_Body;
      E138 := E138 + 1;
      System.Storage_Pools'Elab_Spec;
      E188 := E188 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E186 := E186 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E261 := E261 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E230 := E230 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E178 := E178 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E134 := E134 + 1;
      System.Pool_Global'Elab_Spec;
      E190 := E190 + 1;
      System.Regexp'Elab_Spec;
      E237 := E237 + 1;
      Ada.Directories'Elab_Spec;
      Ada.Directories'Elab_Body;
      E224 := E224 + 1;
      E121 := E121 + 1;
      E119 := E119 + 1;
      E168 := E168 + 1;
      E165 := E165 + 1;
      Aunit.Tests'Elab_Spec;
      E184 := E184 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E172 := E172 + 1;
      Aunit.Test_Results'Elab_Spec;
      E170 := E170 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E163 := E163 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E161 := E161 + 1;
      E159 := E159 + 1;
      Aunit.Reporter'Elab_Spec;
      E123 := E123 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E206 := E206 + 1;
      Aunit.Test_Cases'Elab_Spec;
      E278 := E278 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E214 := E214 + 1;
      E212 := E212 + 1;
      E254 := E254 + 1;
      Fixture_Reader'Elab_Spec;
      E246 := E246 + 1;
      E267 := E267 + 1;
      E269 := E269 + 1;
      E244 := E244 + 1;
      E297 := E297 + 1;
      E287 := E287 + 1;
      E295 := E295 + 1;
      E299 := E299 + 1;
      E293 := E293 + 1;
      E285 := E285 + 1;
      E307 := E307 + 1;
      E309 := E309 + 1;
      E305 := E305 + 1;
      E303 := E303 + 1;
      E282 := E282 + 1;
      E312 := E312 + 1;
      Ricemath_Orbit_Anomaly_Tests'Elab_Spec;
      Ricemath_Orbit_Anomaly_Tests'Elab_Body;
      E218 := E218 + 1;
      Ricemath_Orbit_Lambert_Tests'Elab_Spec;
      Ricemath_Orbit_Lambert_Tests'Elab_Body;
      E280 := E280 + 1;
      Ricemath_Orbit_Part4_Tests'Elab_Spec;
      Ricemath_Orbit_Part4_Tests'Elab_Body;
      E289 := E289 + 1;
      Ricemath_Orbit_Part5_Tests'Elab_Spec;
      Ricemath_Orbit_Part5_Tests'Elab_Body;
      E301 := E301 + 1;
      Ricemath_Orbit_Tests'Elab_Spec;
      Ricemath_Orbit_Tests'Elab_Body;
      E314 := E314 + 1;
      Ricemath_Orbit_Suite'Elab_Body;
      E216 := E216 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_runner");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-float_ops.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-anomaly.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/anomaly_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-kepler.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-stumpff.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-types.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-j2.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-maneuver.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/orbit_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-vector.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-classical.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/part5_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-equinoctial.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/equinoctial_checks.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-lambert.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/ricemath_orbit-propagate.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/propagate_checks.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/ricemath_orbit_anomaly_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/ricemath_orbit_lambert_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/ricemath_orbit_part4_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/ricemath_orbit_part5_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/ricemath_orbit_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/ricemath_orbit_suite.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/test_runner.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/tests/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130489-0c180f747fdb40b9bc88001019d2f836/demand-423066a06abf42108563a3a122869ccd-20261215-032528/work/ada/obj/lib/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
