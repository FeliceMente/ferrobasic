# Recording report

- Original toolchain: 10.70 (builder `C:\Program Files\Anywhere Software\B4J\B4JBuilder.exe`)
- Java: 19.0.2 (Oracle Corporation) (`C:\Java\jdk-19.0.2\bin\java.exe`)
- Platform: Windows 10 10.0
- Locale: en-US (forced) and the machine's, it-IT
- Time zone: UTC (forced, in every run)
- Environment: `FERRO_TEST_ENV=b4x` set, `FERRO_TEST_UNSET` and `_JAVA_OPTIONS` removed (in every run)
- Date: 2026-12-06

223 tests: 17 failed (17 refused by the original toolchain: decide whether they are negative), 4 disagree with what the repository expected.

| Test | Result | Disagrees |
| --- | --- | --- |
| `level0/boolean_less` | rejected, as expected |  |
| `level0/chained_comparison_equal` | rejected, as expected |  |
| `level0/chained_comparison_less` | rejected, as expected |  |
| `level0/char_less_char` | rejected, as expected |  |
| `level0/char_string_compare` | rejected, as expected |  |
| `level0/concat_divide_after` | rejected, as expected |  |
| `level0/concat_minus_after` | rejected, as expected |  |
| `level0/concat_mod_after` | rejected, as expected |  |
| `level0/concat_negative_divided` | rejected, as expected |  |
| `level0/concat_plus_after` | rejected, as expected |  |
| `level0/concat_plus_before` | rejected, as expected |  |
| `level0/concat_times_after` | rejected, as expected |  |
| `level0/concat_times_divided` | rejected, as expected |  |
| `level0/concat_times_mod_before` | rejected, as expected |  |
| `level0/concat_unary_minus` | rejected, as expected |  |
| `level0/const_after_dim_assign` | rejected, as expected |  |
| `level0/const_array_bounds` | rejected, as expected |  |
| `level0/const_array_mutate` | rejected, as expected |  |
| `level0/const_assign` | rejected, as expected |  |
| `level0/const_for_counter` | rejected, as expected |  |
| `level0/const_for_each_untyped` | rejected, as expected |  |
| `level0/const_for_each_variable` | rejected, as expected |  |
| `level0/const_local_dim` | rejected, as expected |  |
| `level0/const_local_dim_no_value` | rejected, as expected |  |
| `level0/const_no_value` | rejected, as expected |  |
| `level0/const_record_field` | rejected, as expected |  |
| `level0/deep_nesting` | output saved (deviation) |  |
| `level0/dim_other_type_after_counter` | rejected, as expected |  |
| `level0/dim_twice_other_type` | rejected, as expected |  |
| `level0/do_loop_while` | rejected, as expected |  |
| `level0/exception_message_class_cast` | recorded |  |
| `level0/exception_message_illegal_argument` | recorded |  |
| `level0/exception_message_index` | recorded |  |
| `level0/exception_message_null_pointer` | recorded |  |
| `level0/exception_message_number_format` | recorded |  |
| `level0/for_each_other_type_after_counter` | rejected, as expected |  |
| `level0/for_each_over_non_collection_object` | rejected, as expected |  |
| `level0/for_each_untyped_assigned_before` | rejected, as expected |  |
| `level0/for_each_untyped_declared_after` | rejected, as expected |  |
| `level0/for_each_untyped_local` | rejected, as expected |  |
| `level0/for_each_untyped_module_variable` | rejected, as expected |  |
| `level0/for_each_untyped_other_type` | rejected, as expected |  |
| `level0/for_each_untyped_parameter` | rejected, as expected |  |
| `level0/for_each_untyped_read_before` | rejected, as expected |  |
| `level0/keyword_name_case` | rejected, as expected |  |
| `level0/keyword_name_case_dim_only` | recorded |  |
| `level0/keyword_name_continue` | rejected, as expected |  |
| `level0/keyword_name_continue_dim_only` | recorded |  |
| `level0/keyword_name_each_for` | rejected, as expected |  |
| `level0/keyword_name_each_for_predeclared` | rejected, as expected |  |
| `level0/keyword_name_each_for_typed` | rejected, as expected |  |
| `level0/keyword_name_else` | rejected, as expected |  |
| `level0/keyword_name_else_dim_only` | recorded |  |
| `level0/keyword_name_end` | rejected, as expected |  |
| `level0/keyword_name_exit` | rejected, as expected |  |
| `level0/keyword_name_exit_dim_only` | recorded |  |
| `level0/keyword_name_next` | rejected, as expected |  |
| `level0/keyword_name_private` | rejected, as expected |  |
| `level0/keyword_name_private_dim_only` | **refused by the original toolchain: decide whether it is negative** |  |
| `level0/keyword_name_public` | rejected, as expected |  |
| `level0/keyword_name_public_dim_only` | **refused by the original toolchain: decide whether it is negative** |  |
| `level0/keyword_name_return` | rejected, as expected |  |
| `level0/keyword_name_return_dim_only` | recorded |  |
| `level0/keyword_name_select` | rejected, as expected |  |
| `level0/keyword_name_step` | rejected, as expected |  |
| `level0/keyword_name_to` | rejected, as expected |  |
| `level0/keyword_name_type` | rejected, as expected |  |
| `level0/keyword_name_until` | rejected, as expected |  |
| `level0/list_from_2d_array` | rejected, as expected |  |
| `level0/list_sort_type_class_fields` | output saved (deviation) |  |
| `level0/local_dim_named_like_sub` | rejected, as expected |  |
| `level0/local_for_each_after_counter_named_like_sub` | rejected, as expected |  |
| `level0/local_for_each_named_like_sub_before_typed` | rejected, as expected |  |
| `level0/local_for_each_named_like_sub_loop_again` | rejected, as expected |  |
| `level0/local_for_each_named_like_sub_member` | rejected, as expected |  |
| `level0/local_for_each_named_like_sub_nested` | rejected, as expected |  |
| `level0/local_for_each_named_like_sub_other_type` | rejected, as expected |  |
| `level0/local_typed_counter_named_like_sub` | rejected, as expected |  |
| `level0/local_typed_for_each_other_type_after_counter_named_like_sub` | rejected, as expected |  |
| `level0/map_keys_add_at_last_in_for_each` | recorded |  |
| `level0/map_keys_clear_in_for_each` | recorded |  |
| `level0/member_on_object` | rejected, as expected |  |
| `level0/missing_process_globals` | rejected, as expected |  |
| `level0/module_variable_named_like_sub` | rejected, as expected |  |
| `level0/number_eq_char` | rejected, as expected |  |
| `level0/number_format_d3` | output saved (deviation) |  |
| `level0/parameter_like_module_variable` | rejected, as expected |  |
| `level0/paren_line_break` | rejected, as expected |  |
| `level0/process_globals_counter_and_for_each` | rejected, as expected |  |
| `level0/process_globals_counter_hidden` | rejected, as expected |  |
| `level0/process_globals_for_each_named_like_sub_before_typed` | rejected, as expected |  |
| `level0/process_globals_for_each_named_like_sub_for_each_again` | rejected, as expected |  |
| `level0/process_globals_for_each_named_like_sub_for_each_elsewhere` | rejected, as expected |  |
| `level0/process_globals_for_each_named_like_sub_nested` | rejected, as expected |  |
| `level0/process_globals_for_each_untyped` | rejected, as expected |  |
| `level0/process_globals_for_each_untyped_assign_before` | rejected, as expected |  |
| `level0/process_globals_for_each_untyped_named_like_builtin_type` | **refused by the original toolchain: decide whether it is negative** |  |
| `level0/process_globals_for_each_untyped_named_like_builtin_type_read_before` | **refused by the original toolchain: decide whether it is negative** |  |
| `level0/process_globals_for_each_untyped_named_like_type_read_before` | recorded |  |
| `level0/process_globals_loop_named_like_bit` | rejected, as expected |  |
| `level0/process_globals_loop_named_like_keyword` | rejected, as expected |  |
| `level0/process_globals_loop_named_like_sub_assign` | rejected, as expected |  |
| `level0/process_globals_loop_named_like_sub_assign_inside` | rejected, as expected |  |
| `level0/process_globals_loop_named_like_sub_for_each_again` | rejected, as expected |  |
| `level0/process_globals_loop_named_like_sub_for_each_elsewhere` | rejected, as expected |  |
| `level0/process_globals_string_loop_named_like_sub_counter_elsewhere` | rejected, as expected |  |
| `level0/process_globals_undeclared_assign` | recorded |  |
| `level0/process_globals_undeclared_read` | rejected, as expected |  |
| `level0/select_range` | rejected, as expected |  |
| `level0/self_printing_record` | output saved (deviation) |  |
| `level0/smart_literal_close_backslash` | rejected, as expected |  |
| `level0/smart_literal_close_dollars` | rejected, as expected |  |
| `level0/smart_literal_close_double` | rejected, as expected |  |
| `level0/smart_literal_open_double` | rejected, as expected |  |
| `level0/sort_partial_d5` | output saved (deviation) |  |
| `level0/sort_type_order_d4` | output saved (deviation) |  |
| `level0/string_less_boolean` | rejected, as expected |  |
| `level0/typed_counter_other_type_after_counter` | rejected, as expected |  |
| `level0/undeclared_read_initializer` | rejected, as expected |  |
| `level0/undeclared_read_log` | rejected, as expected |  |
| `level0/undeclared_read_return` | rejected, as expected |  |
| `level1/bytes_invalid_sequences` | recorded |  |
| `level1/bytes_length_rest` | recorded |  |
| `level1/callsub_boxed_instance` | recorded |  |
| `level1/callsub_delayed_uninitialized` | recorded |  |
| `level1/callsub_error_appstart` | recorded |  |
| `level1/callsub_error_in_event` | recorded |  |
| `level1/callsub_list` | recorded |  |
| `level1/callsub_missing_initialized` | recorded |  |
| `level1/callsub_missing_module` | recorded |  |
| `level1/callsub_missing_uninitialized` | recorded |  |
| `level1/callsub_plain_object` | recorded |  |
| `level1/callsub_private_instance` | recorded |  |
| `level1/callsub_unknown_module` | recorded |  |
| `level1/class_before_initialize_field` | recorded |  |
| `level1/class_before_initialize_flag` | recorded |  |
| `level1/class_before_initialize_sub` | recorded |  |
| `level1/class_equal_alias` | recorded |  |
| `level1/class_equal_distinct` | recorded |  |
| `level1/class_equal_null` | recorded |  |
| `level1/class_get_type` | recorded |  |
| `level1/class_globals_for` | recorded |  |
| `level1/class_globals_statement` | recorded |  |
| `level1/class_globals_sub_name` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/class_initialize_twice` | recorded |  |
| `level1/class_log_instance` | recorded |  |
| `level1/class_me_field` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/class_me_identity` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/class_missing_class_globals` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/class_missing_initialize` | recorded |  |
| `level1/class_process_globals` | recorded |  |
| `level1/class_property_field_collision` | recorded |  |
| `level1/class_property_read_write` | recorded |  |
| `level1/class_property_readonly_write` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/class_property_uppercase_get` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/class_string_instance` | recorded |  |
| `level1/class_timer_target` | recorded |  |
| `level1/datetime_default_zone` | recorded |  |
| `level1/datetime_invalid_patterns` | recorded |  |
| `level1/datetime_now_relations` | recorded |  |
| `level1/datetime_timeparse_today` | recorded |  |
| `level1/environment_name_case` | recorded |  |
| `level1/environment_test_variables` | recorded |  |
| `level1/event_declaration_no_handler` | recorded |  |
| `level1/event_declared_callback` | recorded |  |
| `level1/event_error_with_handler` | recorded |  |
| `level1/event_error_without_handler` | recorded | **yes** |
| `level1/event_undeclared_callback` | recorded |  |
| `level1/initialized_array` | recorded |  |
| `level1/initialized_record` | recorded |  |
| `level1/initialized_wrapped_object` | recorded |  |
| `level1/main_globals_read_module` | recorded |  |
| `level1/me_callsub_code_module` | recorded |  |
| `level1/me_in_code_module` | recorded |  |
| `level1/me_in_main` | recorded |  |
| `level1/message_loop_stop_before_posts` | recorded |  |
| `level1/message_loop_stop_between_posts` | recorded |  |
| `level1/module_component_callsub` | recorded |  |
| `level1/module_component_delayed` | recorded |  |
| `level1/module_component_log` | recorded |  |
| `level1/module_component_subexists` | recorded |  |
| `level1/module_dim_public` | recorded |  |
| `level1/module_globals_read_main` | recorded |  |
| `level1/module_instance_call` | recorded |  |
| `level1/module_instance_field` | recorded |  |
| `level1/module_missing_process_globals` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/module_name_case` | recorded |  |
| `level1/module_name_local` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/module_name_parameter` | recorded |  |
| `level1/module_name_sub` | recorded |  |
| `level1/module_private_field` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/module_private_sub` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/module_same_sub_name` | recorded |  |
| `level1/module_type_qualified` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/module_type_unqualified` | recorded |  |
| `level1/module_unprefixed_call` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/process_globals_order` | recorded |  |
| `level1/process_globals_unused` | recorded |  |
| `level1/regex_invalid_literal` | recorded |  |
| `level1/resumable_as_int` | **refused by the original toolchain: decide whether it is negative** |  |
| `level1/resumable_completed_flag` | recorded |  |
| `level1/resumable_error_after_pause` | recorded |  |
| `level1/resumable_immediate_complete` | recorded |  |
| `level1/resumable_second_wait` | recorded |  |
| `level1/resumable_try_sleep` | recorded |  |
| `level1/sender_after_callsub` | recorded |  |
| `level1/sender_after_sleep` | recorded |  |
| `level1/sender_in_appstart` | recorded |  |
| `level1/sender_in_direct_sub` | recorded |  |
| `level1/sender_timer_tick` | recorded |  |
| `level1/smart_datetime_object` | recorded |  |
| `level1/subexists_boxed_instance` | recorded |  |
| `level1/subexists_list` | recorded |  |
| `level1/subexists_plain_object` | recorded |  |
| `level1/subexists_unknown_module` | recorded |  |
| `level1/system_property_fixed` | recorded | **yes** |
| `level1/timer_bad_tick_signature` | recorded | **yes** |
| `level1/timer_missing_tick` | recorded | **yes** |
| `level1/wait_for_double_argument` | recorded |  |
| `level1/wait_for_event_case` | recorded |  |
| `level1/wait_for_filtered_first` | recorded |  |
| `level1/wait_for_string_argument` | recorded |  |
| `level1/wait_for_unfiltered_first` | recorded |  |

## `level0/deep_nesting`

Compare with the reference output in its `.meta.toml` (D1). It ends with exit code 0.

Output:

```text
1100
```

## `level0/exception_message_class_cast`

No output was expected before (an open question).

## `level0/exception_message_illegal_argument`

No output was expected before (an open question).

## `level0/exception_message_index`

No output was expected before (an open question).

## `level0/exception_message_null_pointer`

No output was expected before (an open question).

## `level0/exception_message_number_format`

No output was expected before (an open question).

## `level0/keyword_name_case_dim_only`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/keyword_name_continue_dim_only`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/keyword_name_else_dim_only`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/keyword_name_exit_dim_only`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/keyword_name_private_dim_only`

The original toolchain refused to build it:

```text
Error: javac: cannot find symbol
On line 11 of the test (the builder's line 16): Dim Private As Int = 4
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level0-keyword_name_private_dim_only
ProjectFile: keyword_name_private_dim_only.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
Compiling layouts code.
Organizing libraries.
Compiling generated Java code.
System.Exception: Error: B4J line: 16
Dim Private As Int = 4
src\b4j\example\main.java:41: error: cannot find symbol
_dim = (int) (4);
^
  symbol:   variable _dim
  location: class main
1 error

   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error: B4J line: 16
Dim Private As Int = 4
src\b4j\example\main.java:41: error: cannot find symbol
_dim = (int) (4);
^
  symbol:   variable _dim
  location: class main
1 error

```

## `level0/keyword_name_public_dim_only`

The original toolchain refused to build it:

```text
Error: javac: cannot find symbol
On line 11 of the test (the builder's line 16): Dim Public As Int = 4
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level0-keyword_name_public_dim_only
ProjectFile: keyword_name_public_dim_only.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
Compiling layouts code.
Organizing libraries.
Compiling generated Java code.
System.Exception: Error: B4J line: 16
Dim Public As Int = 4
src\b4j\example\main.java:41: error: cannot find symbol
_dim = (int) (4);
^
  symbol:   variable _dim
  location: class main
1 error

   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error: B4J line: 16
Dim Public As Int = 4
src\b4j\example\main.java:41: error: cannot find symbol
_dim = (int) (4);
^
  symbol:   variable _dim
  location: class main
1 error

```

## `level0/keyword_name_return_dim_only`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/list_sort_type_class_fields`

Compare with the reference output in its `.meta.toml` (D7). It ends with exit code 0.

Output:

```text
sorted
true
InaccessibleObject
NoSuchField
```

## `level0/map_keys_add_at_last_in_for_each`

No output was expected before (an open question).

## `level0/map_keys_clear_in_for_each`

No output was expected before (an open question).

## `level0/number_format_d3`

Compare with the reference output in its `.meta.toml` (D3). It ends with exit code 0.

Output:

```text
2.85517575702976E19
28,551,757,570,297,602,000
```

## `level0/process_globals_for_each_untyped_named_like_builtin_type`

The original toolchain refused to build it:

```text
Error: long is not a valid identifier.
On line 11 of the test (the builder's line 16): For Each Long In Array As Int(5, 6)
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level0-process_globals_for_each_untyped_named_like_builtin_type
ProjectFile: process_globals_for_each_untyped_named_like_builtin_type.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: long is not a valid identifier.
Error occurred on line: 16 (Main)
    For Each Long In Array As Int(5, 6)
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: long is not a valid identifier.
Error occurred on line: 16 (Main)
    For Each Long In Array As Int(5, 6)
```

## `level0/process_globals_for_each_untyped_named_like_builtin_type_read_before`

The original toolchain refused to build it:

```text
Error: long is not a valid identifier.
On line 11 of the test (the builder's line 16): Log("before=[" & Long & "]")
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level0-process_globals_for_each_untyped_named_like_builtin_type_read_before
ProjectFile: process_globals_for_each_untyped_named_like_builtin_type_read_before.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: long is not a valid identifier.
Error occurred on line: 16 (Main)
    Log("before=[" & Long & "]")
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: long is not a valid identifier.
Error occurred on line: 16 (Main)
    Log("before=[" & Long & "]")
```

## `level0/process_globals_for_each_untyped_named_like_type_read_before`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/process_globals_undeclared_assign`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level0/self_printing_record`

Compare with the reference output in its `.meta.toml` (D6). It ends with exit code 0.

Output:

```text
built
[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) [[IsInitialized=true, Items=(ArrayList) []]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]
```

## `level0/sort_partial_d5`

Compare with the reference output in its `.meta.toml` (D5). It ends with exit code 0.

Output:

```text
true
(ArrayList) [1, 2, 3, x]
```

## `level0/sort_type_order_d4`

Compare with the reference output in its `.meta.toml` (D4). It ends with exit code 0.

Output:

```text
false
true
false
```

## `level1/bytes_invalid_sequences`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/bytes_length_rest`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/callsub_boxed_instance`

No output was expected before (an open question).

## `level1/callsub_delayed_uninitialized`

No output was expected before (an open question).

## `level1/callsub_error_appstart`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/callsub_error_in_event`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/callsub_list`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/callsub_missing_initialized`

No output was expected before (an open question).

## `level1/callsub_missing_module`

No output was expected before (an open question).

## `level1/callsub_missing_uninitialized`

No output was expected before (an open question).

## `level1/callsub_plain_object`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/callsub_private_instance`

No output was expected before (an open question).

## `level1/callsub_unknown_module`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/class_before_initialize_field`

No output was expected before (an open question).

## `level1/class_before_initialize_flag`

No output was expected before (an open question).

## `level1/class_before_initialize_sub`

No output was expected before (an open question).

## `level1/class_equal_alias`

No output was expected before (an open question).

## `level1/class_equal_distinct`

No output was expected before (an open question).

## `level1/class_equal_null`

No output was expected before (an open question).

## `level1/class_get_type`

No output was expected before (an open question).

## `level1/class_globals_for`

No output was expected before (an open question).

## `level1/class_globals_statement`

No output was expected before (an open question).

## `level1/class_globals_sub_name`

The original toolchain refused to build it:

```text
Error: Variable name cannot be the same as a sub name (value).
On line 9 of Person.bas (the builder's line 3): Dim Value As Int = 7
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-class_globals_sub_name
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Variable name cannot be the same as a sub name (value).
Error occurred on line: 3
    Dim Value As Int = 7
Word: value
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Variable name cannot be the same as a sub name (value).
Error occurred on line: 3
    Dim Value As Int = 7
Word: value
```

## `level1/class_initialize_twice`

No output was expected before (an open question).

## `level1/class_log_instance`

No output was expected before (an open question).

## `level1/class_me_field`

The original toolchain refused to build it:

```text
Error: Unknown type: Object
On line 16 of Person.bas (the builder's line 10): Log(Me.N)
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-class_me_field
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Unknown type: Object
Are you missing a library reference?
Error occurred on line: 10
    Log(Me.N)
Word: n
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Unknown type: Object
Are you missing a library reference?
Error occurred on line: 10
    Log(Me.N)
Word: n
```

## `level1/class_me_identity`

The original toolchain refused to build it:

```text
Error: Missing parameter.
On line 15 of Person.bas (the builder's line 9): Log(Me = Other)
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-class_me_identity
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Missing parameter.
Error occurred on line: 9
    Log(Me = Other)
Word: me
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Missing parameter.
Error occurred on line: 9
    Log(Me = Other)
Word: me
```

## `level1/class_missing_class_globals`

The original toolchain refused to build it:

```text
Error: Sub class_globals is missing.
On line 7 of Person.bas (the builder's line 1): 'Class module
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-class_missing_class_globals
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: Sub class_globals is missing.
Error occurred on line: 1 (Person)
'Class module
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: Sub class_globals is missing.
Error occurred on line: 1 (Person)
'Class module
```

## `level1/class_missing_initialize`

No output was expected before (an open question).

## `level1/class_process_globals`

No output was expected before (an open question).

## `level1/class_property_field_collision`

No output was expected before (an open question).

## `level1/class_property_read_write`

No output was expected before (an open question).

## `level1/class_property_readonly_write`

The original toolchain refused to build it:

```text
Error: Property: _text is readonly.
On line 13 of Main.bas (the builder's line 18): p.Text = "a"
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-class_property_readonly_write
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Property: _text is readonly.
Error occurred on line: 18
    p.Text = "a"
Word: =
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Property: _text is readonly.
Error occurred on line: 18
    p.Text = "a"
Word: =
```

## `level1/class_property_uppercase_get`

The original toolchain refused to build it:

```text
Error: Unknown member: text
On line 13 of Main.bas (the builder's line 18): Log(p.Text)
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-class_property_uppercase_get
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Unknown member: text
Error occurred on line: 18
    Log(p.Text)
Word: text
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Unknown member: text
Error occurred on line: 18
    Log(p.Text)
Word: text
```

## `level1/class_string_instance`

No output was expected before (an open question).

## `level1/class_timer_target`

No output was expected before (an open question).

## `level1/datetime_default_zone`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/datetime_invalid_patterns`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/datetime_now_relations`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/datetime_timeparse_today`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/environment_name_case`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/environment_test_variables`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/event_declaration_no_handler`

No output was expected before (an open question).

## `level1/event_declared_callback`

No output was expected before (an open question).

## `level1/event_error_with_handler`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/event_error_without_handler`

The program wrote to stderr:

```text
main._appstart (java line: 44)
java.lang.RuntimeException: java.lang.RuntimeException: java.lang.ArithmeticException: / by zero
	at anywheresoftware.b4a.keywords.Common.CallSub4(Common.java:526)
	at anywheresoftware.b4a.keywords.Common.access$0(Common.java:497)
	at anywheresoftware.b4a.keywords.Common$CallSubDelayedHelper.run(Common.java:571)
	at anywheresoftware.b4a.keywords.SimpleMessageLoop.runMessageLoop(SimpleMessageLoop.java:47)
	at anywheresoftware.b4a.StandardBA.startMessageLoop(StandardBA.java:43)
	at anywheresoftware.b4a.keywords.Common.StartMessageLoop(Common.java:184)
	at b4j.example.main._appstart(main.java:44)
	at java.base/jdk.internal.reflect.DirectMethodHandleAccessor.invoke(DirectMethodHandleAccessor.java:104)
	at java.base/java.lang.reflect.Method.invoke(Method.java:578)
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:117)
	at anywheresoftware.b4a.BA.raiseEvent(BA.java:104)
	at b4j.example.main.main(main.java:28)
Caused by: java.lang.RuntimeException: java.lang.ArithmeticException: / by zero
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:146)
	at anywheresoftware.b4a.keywords.Common.CallSub4(Common.java:517)
	... 11 more
Caused by: java.lang.ArithmeticException: / by zero
	at b4j.example.main._boom(main.java:54)
	at java.base/jdk.internal.reflect.DirectMethodHandleAccessor.invoke(DirectMethodHandleAccessor.java:104)
	at java.base/java.lang.reflect.Method.invoke(Method.java:578)
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:117)
	... 12 more

```

No output was expected before (an open question).

**The metadata said the program ends with exit code 0; it ends with an uncaught `java.lang.RuntimeException`.** The `.meta.toml` now says so.

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/event_undeclared_callback`

No output was expected before (an open question).

## `level1/initialized_array`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/initialized_record`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/initialized_wrapped_object`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/main_globals_read_module`

No output was expected before (an open question).

## `level1/me_callsub_code_module`

No output was expected before (an open question).

## `level1/me_in_code_module`

No output was expected before (an open question).

## `level1/me_in_main`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/message_loop_stop_before_posts`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/message_loop_stop_between_posts`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/module_component_callsub`

No output was expected before (an open question).

## `level1/module_component_delayed`

No output was expected before (an open question).

## `level1/module_component_log`

No output was expected before (an open question).

## `level1/module_component_subexists`

No output was expected before (an open question).

## `level1/module_dim_public`

No output was expected before (an open question).

## `level1/module_globals_read_main`

No output was expected before (an open question).

## `level1/module_instance_call`

No output was expected before (an open question).

## `level1/module_instance_field`

No output was expected before (an open question).

## `level1/module_missing_process_globals`

The original toolchain refused to build it:

```text
Error: Sub process_globals is missing.
On line 7 of Module2.bas (the builder's line 1): 'Static code module
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-module_missing_process_globals
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: Sub process_globals is missing.
Error occurred on line: 1 (Module2)
'Static code module
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: Sub process_globals is missing.
Error occurred on line: 1 (Module2)
'Static code module
```

## `level1/module_name_case`

No output was expected before (an open question).

## `level1/module_name_local`

The original toolchain refused to build it:

```text
Error: Current declaration does not match previous one.
On line 11 of Main.bas (the builder's line 16): Dim Module2 As Int = 7
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-module_name_local
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Current declaration does not match previous one.
Previous: {Type=Module2,Rank=0, RemoteObject=False}
Current: {Type=Int,Rank=0, RemoteObject=True}
Error occurred on line: 16
    Dim Module2 As Int = 7
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Current declaration does not match previous one.
Previous: {Type=Module2,Rank=0, RemoteObject=False}
Current: {Type=Int,Rank=0, RemoteObject=True}
Error occurred on line: 16
    Dim Module2 As Int = 7
```

## `level1/module_name_parameter`

No output was expected before (an open question).

## `level1/module_name_sub`

No output was expected before (an open question).

## `level1/module_private_field`

The original toolchain refused to build it:

```text
Error: Unknown member: p
On line 10 of Main.bas (the builder's line 15): Log(Module2.P)
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-module_private_field
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Unknown member: p
Error occurred on line: 15
    Log(Module2.P)
Word: p
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Unknown member: p
Error occurred on line: 15
    Log(Module2.P)
Word: p
```

## `level1/module_private_sub`

The original toolchain refused to build it:

```text
Error: Unknown member: g
On line 11 of Main.bas (the builder's line 16): Module2.G
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-module_private_sub
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
Java Version: 19
Compiling code.
System.Exception: Error compiling program.
Error description: Unknown member: g
Error occurred on line: 16
    Module2.G
Word: g
   in ff.a(List`1 A_0, String A_1)
   in h8.b.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error compiling program.
Error description: Unknown member: g
Error occurred on line: 16
    Module2.G
Word: g
```

## `level1/module_same_sub_name`

No output was expected before (an open question).

## `level1/module_type_qualified`

The original toolchain refused to build it:

```text
Error: Unknown type: module2
On line 12 of Main.bas (the builder's line 17): Dim p As Module2.Pt
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-module_type_qualified
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: Unknown type: module2
Are you missing a library reference?
Error occurred on line: 17 (Main)
    Dim p As Module2.Pt
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: Unknown type: module2
Are you missing a library reference?
Error occurred on line: 17 (Main)
    Dim p As Module2.Pt
```

## `level1/module_type_unqualified`

No output was expected before (an open question).

## `level1/module_unprefixed_call`

The original toolchain refused to build it:

```text
Error: Undeclared variable 'f' is used before it was assigned any value.
On line 11 of Main.bas (the builder's line 16): F
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-module_unprefixed_call
ProjectFile: Main.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: Undeclared variable 'f' is used before it was assigned any value.
Error occurred on line: 16 (Main)
    F
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: Undeclared variable 'f' is used before it was assigned any value.
Error occurred on line: 16 (Main)
    F
```

## `level1/process_globals_order`

No output was expected before (an open question).

## `level1/process_globals_unused`

No output was expected before (an open question).

## `level1/regex_invalid_literal`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/resumable_as_int`

The original toolchain refused to build it:

```text
Error: Resumable subs return type must be ResumableSub (or none).
On line 14 of the test (the builder's line 19): Sub F As Int
```

Its `.meta.toml` now has `rejected = true` in its `[recording]` table and is still `pending-recording`: decide whether the test is `negative`, or whether the probe itself is wrong.

Builder output:

```text
B4JBuilder v10.70
Global Java version: 19
BaseFolder: C:\recordings25\work\level1-resumable_as_int
ProjectFile: resumable_as_int.b4j
BuildConfiguration: Default,b4j.example
Parsing code.
System.Exception: Error parsing program.
Error description: Resumable subs return type must be ResumableSub (or none).
Error occurred on line: 19 (Main)
Sub F As Int
   in f5.a(ez A_0)
   in h8.a.af()
   in h8.a(a A_0)
   in h7.a(String[] A_0)
   in h7.d(String[] A_0)
Error parsing program.
Error description: Resumable subs return type must be ResumableSub (or none).
Error occurred on line: 19 (Main)
Sub F As Int
```

## `level1/resumable_completed_flag`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/resumable_error_after_pause`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/resumable_immediate_complete`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/resumable_second_wait`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/resumable_try_sleep`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/sender_after_callsub`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/sender_after_sleep`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/sender_in_appstart`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/sender_in_direct_sub`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/sender_timer_tick`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/smart_datetime_object`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/subexists_boxed_instance`

No output was expected before (an open question).

## `level1/subexists_list`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/subexists_plain_object`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/subexists_unknown_module`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/system_property_fixed`

In the machine's locale (it-IT) the output differs:

```text
  zone=UTC
- language=en
- country=US
+ language=it
+ country=IT
```

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/timer_bad_tick_signature`

The program wrote to stderr:

```text
main._appstart (java line: 51)
java.lang.RuntimeException: java.lang.Exception: Sub timer1_tick signature does not match expected signature.
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:146)
	at anywheresoftware.b4a.objects.Timer$TickTack$1.run(Timer.java:135)
	at anywheresoftware.b4a.keywords.SimpleMessageLoop.runMessageLoop(SimpleMessageLoop.java:47)
	at anywheresoftware.b4a.StandardBA.startMessageLoop(StandardBA.java:43)
	at anywheresoftware.b4a.keywords.Common.StartMessageLoop(Common.java:184)
	at b4j.example.main._appstart(main.java:51)
	at java.base/jdk.internal.reflect.DirectMethodHandleAccessor.invoke(DirectMethodHandleAccessor.java:104)
	at java.base/java.lang.reflect.Method.invoke(Method.java:578)
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:117)
	at anywheresoftware.b4a.BA.raiseEvent(BA.java:104)
	at b4j.example.main.main(main.java:28)
Caused by: java.lang.Exception: Sub timer1_tick signature does not match expected signature.
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:119)
	... 10 more

```

No output was expected before (an open question).

**The metadata said the program ends with exit code 0; it ends with an uncaught `java.lang.RuntimeException`.** The `.meta.toml` now says so.

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/timer_missing_tick`

The program wrote to stderr:

```text
main._appstart (java line: 51)
java.lang.RuntimeException: java.lang.Exception: Sub timer1_tick was not found.
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:146)
	at anywheresoftware.b4a.objects.Timer$TickTack$1.run(Timer.java:135)
	at anywheresoftware.b4a.keywords.SimpleMessageLoop.runMessageLoop(SimpleMessageLoop.java:47)
	at anywheresoftware.b4a.StandardBA.startMessageLoop(StandardBA.java:43)
	at anywheresoftware.b4a.keywords.Common.StartMessageLoop(Common.java:184)
	at b4j.example.main._appstart(main.java:51)
	at java.base/jdk.internal.reflect.DirectMethodHandleAccessor.invoke(DirectMethodHandleAccessor.java:104)
	at java.base/java.lang.reflect.Method.invoke(Method.java:578)
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:117)
	at anywheresoftware.b4a.BA.raiseEvent(BA.java:104)
	at b4j.example.main.main(main.java:28)
Caused by: java.lang.Exception: Sub timer1_tick was not found.
	at anywheresoftware.b4a.BA.raiseEvent2(BA.java:124)
	... 10 more

```

No output was expected before (an open question).

**The metadata said the program ends with exit code 0; it ends with an uncaught `java.lang.RuntimeException`.** The `.meta.toml` now says so.

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/wait_for_double_argument`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/wait_for_event_case`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/wait_for_filtered_first`

No output was expected before (an open question).

## `level1/wait_for_string_argument`

No output was expected before (an open question).

FerroBASIC rejects this test (`ferro_rejects`): decide what to do with it now that its output is known.

## `level1/wait_for_unfiltered_first`

No output was expected before (an open question).

## Files

- `tests/conformance/`: the new `.expected` and `.meta.toml` files, at their place in the repository (a refused pending probe's `.meta.toml` too).
- `deviation-outputs/`: what the deviation tests print, to compare by hand.
- `remove.txt`: the `.provisional` files the recordings replace.

## Import notes

- Run against `dev` at `b6e9f9c`, with the recorder built there: the
  report does not name the commit, but the recorder's dry run there lists
  the same 223 tests, and the recorder's code is unchanged on `dev` since
  (#177 changed only its README and tests).
- The header is as the [test contract](../compatibility-testing.md#machine-dependent-values)
  of OD5 asks: the zone is forced to UTC in every run, `FERRO_TEST_ENV=b4x`
  is set, and `FERRO_TEST_UNSET` and `_JAVA_OPTIONS` are removed.
  `level1/datetime_default_zone` prints `offset=0`,
  `level1/environment_test_variables` `set=b4x` and `unset=fallback`, and
  `level1/datetime_now_relations` only `true`, so it needs no re-run.
- `level1/system_property_fixed` is listed as disagreeing only because the
  run in the machine's locale (it-IT) prints `language=it` and
  `country=IT`: those properties are meant to follow the locale, and the
  reference run prints `zone=UTC`, `language=en`, `country=US`. The
  recording is imported as written.
- `level1/environment_name_case` prints `lower=true` and `mixed=true`:
  Windows finds the variable whatever the case of its name. The owner
  chose to emulate that on every host when task F implements
  `GetEnvironmentVariable`, rather than record a deviation for Linux and
  macOS.
- The module line mapping works: every refusal in a test of several
  modules names a file and a line that match the module, such as "On line
  9 of Person.bas (the builder's line 3)". This confirms task B's
  assumption that the builder counts a module's lines from the line after
  its `@EndOfDesignText@`. `level1/process_globals_order` prints `main
  globals`, `module2 globals`, `appstart`, `module2 hello`.
- The 6 deviation outputs equal run 24's.
- The 89 Level 1 and 2 tests B4J built are imported as the recorder wrote
  them (`status = "recorded"`, with `Main.expected` for a test of several
  modules, and `ferro_rejects` kept on a single-file one): FerroBASIC
  counts them as pending until task F implements them, under the
  [folder rule](../compatibility-testing.md#test-file-layout) and the rule
  for [recorded tests of a later level](../compatibility-testing.md#recorded-tests-of-a-later-level).
  Three end on an uncaught `java.lang.RuntimeException`, which the
  recorder wrote as `uncaught_error`: `event_error_without_handler`,
  `timer_bad_tick_signature` ("Sub timer1_tick signature does not match
  expected signature.") and `timer_missing_tick` ("Sub timer1_tick was not
  found."); that is the "disagrees" mark on them.
- Of the 17 refused probes, 16 are classified `negative`: the 4 Level 0
  ones (`keyword_name_private_dim_only` and `_public_dim_only`, "javac:
  cannot find symbol"; the two untyped `Process_Globals` loops over
  `Long`, "long is not a valid identifier.") and 12 Level 1 and 2 ones,
  each B4J's answer to its compile-error question. `class_me_field`
  ("Unknown type: Object") and `class_property_uppercase_get` ("Unknown
  member: text") answer their questions too: `Me` is an `Object`, and only
  the lower-case `get` prefix makes a property. `class_me_identity`
  ("Missing parameter." on `Log(Me = Other)`) does not answer its
  question, so it stays pending, and new probe
  `level1/class_me_identity_object` asks it with `Me` held in an `Object`.
- FerroBASIC built `process_globals_for_each_untyped_named_like_builtin_type`,
  so it now refuses an untyped `Process_Globals` loop over `Long` with
  B4J's words, at the loop or at a read of `Long` before it, and one over
  another built-in type's name as not known yet, with three probes for
  the next run (`Int`, `String`, `Map`). The other 15 negatives were
  already refused.
- `class_missing_initialize` declares an instance and never calls
  `Initialize`, so new probe `level1/class_missing_initialize_call` asks
  whether that call builds, and runs `Class_Globals`.
- `map_keys_add_at_last_in_for_each`, `map_keys_clear_in_for_each` and
  `exception_message_number_format` print what FerroBASIC prints and pass.
- The other 11 Level 0 recordings need FerroBASIC changes, so each is
  imported with its change, in its own pull request, and stays pending
  until then: the five `keyword_name_*_dim_only` that build (`declared`),
  `process_globals_for_each_untyped_named_like_type_read_before`
  (`before=[null]`, `6`) and `process_globals_undeclared_assign`
  (`after=9`, `type=java.lang.String`), and four exception-message probes
  (`exception_message_class_cast`, `_illegal_argument`, `_index`,
  `_null_pointer`).
- The run 25 probes' commented `[recording]` templates start "# Recording
  run 25; filled in by tools/recorder.", which the recorder does not
  recognize (it removes only "# Filled in by tools/recorder"), so it left
  them above the table it wrote. The import removes those comments; the
  tables are as written.
