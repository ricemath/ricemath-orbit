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
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_orbit__kepler_E");
   E305 : Short_Integer; pragma Import (Ada, E305, "ricemath_orbit__stumpff_E");
   E286 : Short_Integer; pragma Import (Ada, E286, "ricemath_orbit__j2_E");
   E291 : Short_Integer; pragma Import (Ada, E291, "ricemath_orbit__maneuver_E");
   E284 : Short_Integer; pragma Import (Ada, E284, "orbit_replay_E");
   E299 : Short_Integer; pragma Import (Ada, E299, "ricemath_orbit__vector_E");
   E301 : Short_Integer; pragma Import (Ada, E301, "ricemath_orbit__classical_E");
   E303 : Short_Integer; pragma Import (Ada, E303, "part5_replay_E");
   E297 : Short_Integer; pragma Import (Ada, E297, "ricemath_orbit__equinoctial_E");
   E295 : Short_Integer; pragma Import (Ada, E295, "equinoctial_checks_E");
   E218 : Short_Integer; pragma Import (Ada, E218, "ricemath_orbit_anomaly_tests_E");
   E280 : Short_Integer; pragma Import (Ada, E280, "ricemath_orbit_part4_tests_E");
   E293 : Short_Integer; pragma Import (Ada, E293, "ricemath_orbit_part5_tests_E");
   E307 : Short_Integer; pragma Import (Ada, E307, "ricemath_orbit_tests_E");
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
         E307 := E307 - 1;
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
         E293 := E293 - 1;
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
         E280 := E280 - 1;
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
         pragma Import (Ada, F8, "ricemath_orbit_anomaly_tests__finalize_body");
      begin
         E218 := E218 - 1;
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "ricemath_orbit_anomaly_tests__finalize_spec");
      begin
         F9;
      end;
      E246 := E246 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "fixture_reader__finalize_spec");
      begin
         F10;
      end;
      E214 := E214 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "aunit__test_suites__finalize_spec");
      begin
         F11;
      end;
      E278 := E278 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "aunit__test_cases__finalize_spec");
      begin
         F12;
      end;
      E206 := E206 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__reporter__text__finalize_spec");
      begin
         F13;
      end;
      E159 := E159 - 1;
      E161 := E161 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__simple_test_cases__finalize_spec");
      begin
         F14;
      end;
      declare
         procedure F15;
         pragma Import (Ada, F15, "aunit__test_filters__finalize_spec");
      begin
         F15;
      end;
      E163 := E163 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "aunit__assertions__finalize_spec");
      begin
         F16;
      end;
      E170 := E170 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "aunit__test_results__finalize_spec");
      begin
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "aunit__tests__finalize_spec");
      begin
         E184 := E184 - 1;
         F18;
      end;
      declare
         procedure F19;
         pragma Import (Ada, F19, "ada__directories__finalize_body");
      begin
         E224 := E224 - 1;
         F19;
      end;
      declare
         procedure F20;
         pragma Import (Ada, F20, "ada__directories__finalize_spec");
      begin
         F20;
      end;
      E237 := E237 - 1;
      declare
         procedure F21;
         pragma Import (Ada, F21, "system__regexp__finalize_spec");
      begin
         F21;
      end;
      E190 := E190 - 1;
      declare
         procedure F22;
         pragma Import (Ada, F22, "system__pool_global__finalize_spec");
      begin
         F22;
      end;
      E134 := E134 - 1;
      declare
         procedure F23;
         pragma Import (Ada, F23, "ada__text_io__finalize_spec");
      begin
         F23;
      end;
      E230 := E230 - 1;
      declare
         procedure F24;
         pragma Import (Ada, F24, "ada__strings__unbounded__finalize_spec");
      begin
         F24;
      end;
      E261 := E261 - 1;
      declare
         procedure F25;
         pragma Import (Ada, F25, "system__storage_pools__subpools__finalize_spec");
      begin
         F25;
      end;
      E186 := E186 - 1;
      declare
         procedure F26;
         pragma Import (Ada, F26, "system__finalization_masters__finalize_spec");
      begin
         F26;
      end;
      declare
         procedure F27;
         pragma Import (Ada, F27, "system__file_io__finalize_body");
      begin
         E138 := E138 - 1;
         F27;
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
      Num_Specific_Dispatching : In
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 12340 bytes)
