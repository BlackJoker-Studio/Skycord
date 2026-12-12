;; Message size – example Skycord plugin (host API v1)
;;
;; Reads its "size" setting and contributes one CSS rule that changes the
;; font size of chat messages. Uses the permissions `settings` and `styles`.
;; Build: cargo run -p skycord-wat2wasm -- plugin.wat plugin.wasm
(module
  (import "skycord" "log" (func $log (param i32 i32 i32)))
  (import "skycord" "setting_get" (func $setting_get (param i32 i32 i32 i32) (result i32)))
  (import "skycord" "add_css" (func $add_css (param i32 i32) (result i32)))

  (memory (export "memory") 1)

  (data (i32.const 0) "size")
  (data (i32.const 32) "message-size: small")
  (data (i32.const 64) "message-size: large")
  (data (i32.const 96) "message-size: normal (no css)")
  (data (i32.const 256) "[id^=\"message-content-\"]{font-size:12px !important;line-height:1.3 !important}")
  (data (i32.const 512) "[id^=\"message-content-\"]{font-size:16px !important;line-height:1.45 !important}")

  (func (export "skycord_api_version") (result i32) (i32.const 1))

  (func (export "skycord_init") (result i32)
    (local $len i32)
    ;; read the setting value into 160..176
    (local.set $len (call $setting_get (i32.const 0) (i32.const 4) (i32.const 160) (i32.const 16)))
    (if (i32.lt_s (local.get $len) (i32.const 1))
      (then (return (i32.const 0))))
    ;; first letter decides: s(mall) / l(arge) / anything else = normal
    (if (i32.eq (i32.load8_u (i32.const 160)) (i32.const 115))
      (then
        (call $log (i32.const 1) (i32.const 32) (i32.const 19))
        (return (select (i32.const 0) (i32.const 1)
          (i32.ge_s (call $add_css (i32.const 256) (i32.const 78)) (i32.const 0))))))
    (if (i32.eq (i32.load8_u (i32.const 160)) (i32.const 108))
      (then
        (call $log (i32.const 1) (i32.const 64) (i32.const 19))
        (return (select (i32.const 0) (i32.const 1)
          (i32.ge_s (call $add_css (i32.const 512) (i32.const 79)) (i32.const 0))))))
    (call $log (i32.const 1) (i32.const 96) (i32.const 29))
    (i32.const 0)))
