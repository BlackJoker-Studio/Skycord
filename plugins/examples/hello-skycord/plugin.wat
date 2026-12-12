;; Hello Skycord – minimal example plugin (host API v1)
;;
;; Logs its "greeting" setting and shows it as a notification in the
;; launcher. Uses the permissions `settings` and `notifications`.
;; Build: cargo run -p skycord-wat2wasm -- plugin.wat plugin.wasm
(module
  (import "skycord" "log" (func $log (param i32 i32 i32)))
  (import "skycord" "setting_get" (func $setting_get (param i32 i32 i32 i32) (result i32)))
  (import "skycord" "notify" (func $notify (param i32 i32) (result i32)))

  (memory (export "memory") 1)
  (data (i32.const 0) "greeting")
  (data (i32.const 16) "hello-skycord: started")

  (func (export "skycord_api_version") (result i32) (i32.const 1))

  (func (export "skycord_init") (result i32)
    (local $len i32)
    (call $log (i32.const 1) (i32.const 16) (i32.const 22))
    ;; greeting text is copied to 256.. (max 200 bytes)
    (local.set $len (call $setting_get (i32.const 0) (i32.const 8) (i32.const 256) (i32.const 200)))
    (if (i32.gt_s (local.get $len) (i32.const 200)) (then (local.set $len (i32.const 200))))
    (if (i32.gt_s (local.get $len) (i32.const 0))
      (then (drop (call $notify (i32.const 256) (local.get $len)))))
    (i32.const 0)))
