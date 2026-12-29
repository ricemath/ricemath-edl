--  The one list of the modules of the Rust crate that the Ada library does not have yet (complete).
--  The coverage test (ada/tests/coverage_tests.adb) fails when a function of a module that is not
--  on this list is missing, and when a module on this list is complete: remove it then.
package Ricemath_Edl.Catalog is

   Open_Modules : constant String := "settings";

end Ricemath_Edl.Catalog;
