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
   E224 : Short_Integer; pragma Import (Ada, E224, "ada__assertions_E");
   E105 : Short_Integer; pragma Import (Ada, E105, "ada__strings__utf_encoding_E");
   E113 : Short_Integer; pragma Import (Ada, E113, "ada__tags_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__text_buffers_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "gnat_E");
   E150 : Short_Integer; pragma Import (Ada, E150, "ada__streams_E");
   E162 : Short_Integer; pragma Import (Ada, E162, "system__file_control_block_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "system__finalization_root_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "ada__finalization_E");
   E158 : Short_Integer; pragma Import (Ada, E158, "system__file_io_E");
   E181 : Short_Integer; pragma Import (Ada, E181, "system__storage_pools_E");
   E179 : Short_Integer; pragma Import (Ada, E179, "system__finalization_masters_E");
   E226 : Short_Integer; pragma Import (Ada, E226, "system__storage_pools__subpools_E");
   E234 : Short_Integer; pragma Import (Ada, E234, "ada__strings__unbounded_E");
   E138 : Short_Integer; pragma Import (Ada, E138, "ada__calendar_E");
   E148 : Short_Integer; pragma Import (Ada, E148, "ada__text_io_E");
   E183 : Short_Integer; pragma Import (Ada, E183, "system__pool_global_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__memory_E");
   E128 : Short_Integer; pragma Import (Ada, E128, "aunit__memory__utils_E");
   E125 : Short_Integer; pragma Import (Ada, E125, "ada_containers__aunit_lists_E");
   E177 : Short_Integer; pragma Import (Ada, E177, "aunit__tests_E");
   E132 : Short_Integer; pragma Import (Ada, E132, "aunit__time_measure_E");
   E130 : Short_Integer; pragma Import (Ada, E130, "aunit__test_results_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "aunit__assertions_E");
   E192 : Short_Integer; pragma Import (Ada, E192, "aunit__test_filters_E");
   E194 : Short_Integer; pragma Import (Ada, E194, "aunit__simple_test_cases_E");
   E189 : Short_Integer; pragma Import (Ada, E189, "aunit__reporter_E");
   E206 : Short_Integer; pragma Import (Ada, E206, "aunit__reporter__text_E");
   E218 : Short_Integer; pragma Import (Ada, E218, "aunit__test_fixtures_E");
   E216 : Short_Integer; pragma Import (Ada, E216, "aunit__test_caller_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__test_suites_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__run_E");
   E232 : Short_Integer; pragma Import (Ada, E232, "fixture_reader_E");
   E247 : Short_Integer; pragma Import (Ada, E247, "replay_E");
   E249 : Short_Integer; pragma Import (Ada, E249, "ricemath_units_glue__float_ops_E");
   E230 : Short_Integer; pragma Import (Ada, E230, "test_fixture_reader_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E214 := E214 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "aunit__test_suites__finalize_spec");
      begin
         F1;
      end;
      E218 := E218 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "aunit__test_fixtures__finalize_spec");
      begin
         F2;
      end;
      E206 := E206 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "aunit__reporter__text__finalize_spec");
      begin
         F3;
      end;
      E192 := E192 - 1;
      E194 := E194 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "aunit__simple_test_cases__finalize_spec");
      begin
         F4;
      end;
      declare
         procedure F5;
         pragma Import (Ada, F5, "aunit__test_filters__finalize_spec");
      begin
         F5;
      end;
      E123 := E123 - 1;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__assertions__finalize_spec");
      begin
         F6;
      end;
      E130 := E130 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__test_results__finalize_spec");
      begin
         F7;
      end;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__tests__finalize_spec");
      begin
         E177 := E177 - 1;
         F8;
      end;
      E183 := E183 - 1;
      declare
         procedure F9;
         pragma Import (Ada, F9, "system__pool_global__finalize_spec");
      begin
         F9;
      end;
      E148 := E148 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "ada__text_io__finalize_spec");
      begin
         F10;
      end;
      E234 := E234 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "ada__strings__unbounded__finalize_spec");
      begin
         F11;
      end;
      E226 := E226 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "system__storage_pools__subpools__finalize_spec");
      begin
         F12;
      end;
      E179 := E179 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "system__finalization_masters__finalize_spec");
      begin
         F13;
      end;
      declare
         procedure F14;
         pragma Import (Ada, F14, "system__file_io__finalize_body");
      begin
         E158 := E158 - 1;
         F14;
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
      E224 := E224 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E105 := E105 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E113 := E113 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E103 := E103 + 1;
      Gnat'Elab_Spec;
      E186 := E186 + 1;
      Ada.Streams'Elab_Spec;
      E150 := E150 + 1;
      System.File_Control_Block'Elab_Spec;
      E162 := E162 + 1;
      System.Finalization_Root'Elab_Spec;
      E161 := E161 + 1;
      Ada.Finalization'Elab_Spec;
      E159 := E159 + 1;
      System.File_Io'Elab_Body;
      E158 := E158 + 1;
      System.Storage_Pools'Elab_Spec;
      E181 := E181 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E179 := E179 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E226 := E226 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E234 := E234 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E138 := E138 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E148 := E148 + 1;
      System.Pool_Global'Elab_Spec;
      E183 := E183 + 1;
      E121 := E121 + 1;
      E119 := E119 + 1;
      E128 := E128 + 1;
      E125 := E125 + 1;
      Aunit.Tests'Elab_Spec;
      E177 := E177 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E132 := E132 + 1;
      Aunit.Test_Results'Elab_Spec;
      E130 := E130 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E123 := E123 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E194 := E194 + 1;
      E192 := E192 + 1;
      Aunit.Reporter'Elab_Spec;
      E189 := E189 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E206 := E206 + 1;
      Aunit.Test_Fixtures'Elab_Spec;
      E218 := E218 + 1;
      E216 := E216 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E214 := E214 + 1;
      E212 := E212 + 1;
      Fixture_Reader'Elab_Spec;
      E232 := E232 + 1;
      E247 := E247 + 1;
      E249 := E249 + 1;
      E230 := E230 + 1;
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
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/obj/lib/ricemath_units_glue.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/tests/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/tests/obj/tests/replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/obj/lib/ricemath_units_glue-float_ops.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/tests/obj/tests/test_fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/tests/obj/tests/test_runner.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/tests/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-128491-fb1fcb7feddc41e6a4b47392086c9dcd/demand-f260085120cf49828b3c35bfcf6bad70-20261214-205635/work/ada/obj/lib/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -ldl
--  END Object file/option list   

end ada_main;
