pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_runner.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_runner.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E069 : Short_Integer; pragma Import (Ada, E069, "system__os_lib_E");
   E016 : Short_Integer; pragma Import (Ada, E016, "ada__exceptions_E");
   E012 : Short_Integer; pragma Import (Ada, E012, "system__soft_links_E");
   E010 : Short_Integer; pragma Import (Ada, E010, "system__exception_table_E");
   E035 : Short_Integer; pragma Import (Ada, E035, "ada__containers_E");
   E064 : Short_Integer; pragma Import (Ada, E064, "ada__io_exceptions_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "ada__numerics_E");
   E007 : Short_Integer; pragma Import (Ada, E007, "ada__strings_E");
   E053 : Short_Integer; pragma Import (Ada, E053, "ada__strings__maps_E");
   E056 : Short_Integer; pragma Import (Ada, E056, "ada__strings__maps__constants_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "interfaces__c_E");
   E019 : Short_Integer; pragma Import (Ada, E019, "system__exceptions_E");
   E080 : Short_Integer; pragma Import (Ada, E080, "system__object_reader_E");
   E047 : Short_Integer; pragma Import (Ada, E047, "system__dwarf_lines_E");
   E099 : Short_Integer; pragma Import (Ada, E099, "system__soft_links__initialize_E");
   E034 : Short_Integer; pragma Import (Ada, E034, "system__traceback__symbolic_E");
   E250 : Short_Integer; pragma Import (Ada, E250, "ada__assertions_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__utf_encoding_E");
   E111 : Short_Integer; pragma Import (Ada, E111, "ada__tags_E");
   E005 : Short_Integer; pragma Import (Ada, E005, "ada__strings__text_buffers_E");
   E191 : Short_Integer; pragma Import (Ada, E191, "gnat_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "ada__streams_E");
   E140 : Short_Integer; pragma Import (Ada, E140, "system__file_control_block_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "system__finalization_root_E");
   E137 : Short_Integer; pragma Import (Ada, E137, "ada__finalization_E");
   E136 : Short_Integer; pragma Import (Ada, E136, "system__file_io_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__storage_pools_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "system__finalization_masters_E");
   E259 : Short_Integer; pragma Import (Ada, E259, "system__storage_pools__subpools_E");
   E228 : Short_Integer; pragma Import (Ada, E228, "ada__strings__unbounded_E");
   E176 : Short_Integer; pragma Import (Ada, E176, "ada__calendar_E");
   E132 : Short_Integer; pragma Import (Ada, E132, "ada__text_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__pool_global_E");
   E235 : Short_Integer; pragma Import (Ada, E235, "system__regexp_E");
   E222 : Short_Integer; pragma Import (Ada, E222, "ada__directories_E");
   E117 : Short_Integer; pragma Import (Ada, E117, "aunit_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit__memory_E");
   E166 : Short_Integer; pragma Import (Ada, E166, "aunit__memory__utils_E");
   E163 : Short_Integer; pragma Import (Ada, E163, "ada_containers__aunit_lists_E");
   E182 : Short_Integer; pragma Import (Ada, E182, "aunit__tests_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "aunit__time_measure_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "aunit__test_results_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "aunit__assertions_E");
   E157 : Short_Integer; pragma Import (Ada, E157, "aunit__test_filters_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "aunit__simple_test_cases_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__reporter_E");
   E204 : Short_Integer; pragma Import (Ada, E204, "aunit__reporter__text_E");
   E276 : Short_Integer; pragma Import (Ada, E276, "aunit__test_cases_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__test_suites_E");
   E210 : Short_Integer; pragma Import (Ada, E210, "aunit__run_E");
   E252 : Short_Integer; pragma Import (Ada, E252, "ricemath_orbit__float_ops_E");
   E244 : Short_Integer; pragma Import (Ada, E244, "fixture_reader_E");
   E265 : Short_Integer; pragma Import (Ada, E265, "replay_E");
   E267 : Short_Integer; pragma Import (Ada, E267, "ricemath_orbit__anomaly_E");
   E242 : Short_Integer; pragma Import (Ada, E242, "anomaly_replay_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "ricemath_orbit__kepler_E");
   E284 : Short_Integer; pragma Import (Ada, E284, "ricemath_orbit__j2_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_orbit__maneuver_E");
   E282 : Short_Integer; pragma Import (Ada, E282, "orbit_replay_E");
   E216 : Short_Integer; pragma Import (Ada, E216, "ricemath_orbit_anomaly_tests_E");
   E278 : Short_Integer; pragma Import (Ada, E278, "ricemath_orbit_part4_tests_E");
   E291 : Short_Integer; pragma Import (Ada, E291, "ricemath_orbit_tests_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "ricemath_orbit_suite_E");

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
         E214 := E214 - 1;
         F1;
      end;
      declare
         procedure F2;
         pragma Import (Ada, F2, "ricemath_orbit_tests__finalize_body");
      begin
         E291 := E291 - 1;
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
         pragma Import (Ada, F4, "ricemath_orbit_part4_tests__finalize_body");
      begin
         E278 := E278 - 1;
         F4;
      end;
      declare
         procedure F5;
         pragma Import (Ada, F5, "ricemath_orbit_part4_tests__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "ricemath_orbit_anomaly_tests__finalize_body");
      begin
         E216 := E216 - 1;
         F6;
      end;
      declare
         procedure F7;
         pragma Import (Ada, F7, "ricemath_orbit_anomaly_tests__finalize_spec");
      begin
         F7;
      end;
      E244 := E244 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "fixture_reader__finalize_spec");
      begin
         F8;
      end;
      E212 := E212 - 1;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__test_suites__finalize_spec");
      begin
         F9;
      end;
      E276 := E276 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "aunit__test_cases__finalize_spec");
      begin
         F10;
      end;
      E204 := E204 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "aunit__reporter__text__finalize_spec");
      begin
         F11;
      end;
      E157 := E157 - 1;
      E159 := E159 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "aunit__simple_test_cases__finalize_spec");
      begin
         F12;
      end;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__test_filters__finalize_spec");
      begin
         F13;
      end;
      E161 := E161 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__assertions__finalize_spec");
      begin
         F14;
      end;
      E168 := E168 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "aunit__test_results__finalize_spec");
      begin
         F15;
      end;
      declare
         procedure F16;
         pragma Import (Ada, F16, "aunit__tests__finalize_spec");
      begin
         E182 := E182 - 1;
         F16;
      end;
      declare
         procedure F17;
         pragma Import (Ada, F17, "ada__directories__finalize_body");
      begin
         E222 := E222 - 1;
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "ada__directories__finalize_spec");
      begin
         F18;
      end;
      E235 := E235 - 1;
      declare
         procedure F19;
         pragma Import (Ada, F19, "system__regexp__finalize_spec");
      begin
         F19;
      end;
      E188 := E188 - 1;
      declare
         procedure F20;
         pragma Import (Ada, F20, "system__pool_global__finalize_spec");
      begin
         F20;
      end;
      E132 := E132 - 1;
      declare
         procedure F21;
         pragma Import (Ada, F21, "ada__text_io__finalize_spec");
      begin
         F21;
      end;
      E228 := E228 - 1;
      declare
         procedure F22;
         pragma Import (Ada, F22, "ada__strings__unbounded__finalize_spec");
      begin
         F22;
      end;
      E259 := E259 - 1;
      declare
         procedure F23;
         pragma Import (Ada, F23, "system__storage_pools__subpools__finalize_spec");
      begin
         F23;
      end;
      E184 := E184 - 1;
      declare
         procedure F24;
         pragma Import (Ada, F24, "system__finalization_masters__finalize_spec");
      begin
         F24;
      end;
      declare
         procedure F25;
         pragma Import (Ada, F25, "system__file_io__finalize_body");
      begin
         E136 := E136 - 1;
         F25;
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
      Bind_Env_Addr : Sy
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 9839 bytes)
