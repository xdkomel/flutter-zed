# Zed Flutter

A [Flutter](https://flutter.dev/) extension for [Zed](https://zed.dev).

## Documentation

- Specify `"label"`
- Specify `"adapter": "Flutter"`
- `request` property is required
- In `args` pass 
    - `"-d" "<device name>"` from `flutter devices` when the device is ambiguous, won't start otherwise
    - `"--release"` or other flags
    - `"--flavor=<flavor name>"`
    - `"--dart-define=<KEY>=<VALUE>"`

#### Hot Reload and Hot Restart

Can't be implemented until Zed debug adapters don't support unstandardized DAP requests/events 

## Development

To develop this extension, see the [Developing Extensions](https://zed.dev/docs/extensions/developing-extensions) section of the Zed docs.

## Acknowledgements

This extension is possible thanks to the [Zed Dart extension](https://zed.dev/docs/languages/dart).
