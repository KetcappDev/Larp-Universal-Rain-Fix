# Larp Universal Rain Fix

Brings the rain back when the console build (1.0.2.1) is run through the **larp** PC layer, on **any fork** of it.

Without it, rain clouds roll in but nothing falls, and some saves hardly ever get rainy weather at all.

- **Works with every larp fork.** It isn't a fork itself, so there's nothing to switch to. Keep the fork you already use. It finds the game in memory by a code signature, so it doesn't depend on any one fork's layout. If your fork renamed `larp.exe`, add `-Process <name>`.
- **Fixes the cause, not a symptom.** It repairs the broken rain for all 53 rainy and stormy weather types (thunder included), and it unsticks the season. No forced weather, no fake rain loop.
- **No install, no game files touched.** It patches the running game's memory. Close the game and everything is back to stock.
- **Double-click and play.** Pick a season, keep the window open, and it shows the current weather live.

➡ **[HOW-TO-USE.md](HOW-TO-USE.md)** covers setup, options and troubleshooting.

## As a DLL mod (`bin\mods`)

No window to keep open: download **`rain-fix.dll`** from [Releases](../../releases/latest) and put it in your fork's `bin\mods` folder (make the folder if it isn't there). The fork loads it when the game starts.

- It fixes the rain and the thunder (the 53 types above), and lets go of weather a mission left held (see below). The season stays the game's or your fork's weather fix's. To pick a season, use the script with `-Season`.
- It writes `rain-fix.log` next to itself. A working run ends with `59 weather fields mended: rainy types rain, thunder rains`.
- `LARP_RAIN_FIX=0` turns it off without removing it. `LARP_RAIN_FIX_HOLD=0` keeps only the held-weather part off.
- Tested on larp-more-better 0.6.3. It works on any fork whose larp loads DLLs from `bin\mods` (more-better and the forks built on it, larp frontier, and others). A fork that only loads a `winmm.dll` proxy won't load it from there.
- Remove the file to uninstall.

The source is in [`dll/`](dll) (Rust: `cargo build --release`).

## What's wrong, and what the fix does

There are four separate bugs:

1. **Rainy weather that doesn't rain.** Every weather type points to a precipitation preset. The rain, shower, drizzle, thunderstorm and tropical-storm types the weather cycle uses all point to regional presets with zero rain. The fix points them at the game's own rainy presets instead (45 types), so rain weather actually rains.
2. **Thunder that never rains.** Thunder and thunder-and-lightning bring black clouds and lightning for hours, but no rain, because their presets are dry and they have no rain particles (the particle set every dry kind has). The rain stops just as the storm comes. The fix gives them the thunderstorm's preset and rain particles, so they rain hard under their own lightning (8 types).
3. **A save stuck in winter.** The weather follows one of four seasons. Winter is the driest, with rain on about 1 day in 4. Only loading a save, a story script or an event's save/restore ever changes the season. The calendar never does, so a save that starts in winter stays there. The fix sets the season you pick, or follows the in-game month (**Regular**).

4. **Weather a mission leaves held.** Missions and scripts lock the weather and some never let go, so the sky stays the same for hours. The fix lets go 15 seconds after a mission ends, or after 2 minutes of the same held weather when no mission is running (a stuck script or a trainer), and the game blends straight into the hour's weather. This is what sov87's fix does too, so beside it (or a fork with it built in and switched on) this part steps aside by itself. `-KeepHeld` (script) or `LARP_RAIN_FIX_HOLD=0` (DLL) turns it off.

Optional **longer rain** (`-Wetter`) also turns the cloudy hours on either side of a shower wet, so it rains for hours instead of minutes.

| Season | Days with rain |
|---|---|
| Regular (follows the month) | ~73% over a year |
| Summer | ~95% |
| Autumn | ~96% |
| Spring | ~78% |
| Winter | ~23% |

## Using it with sov87's larp-weather-fix

[sov87/larp-weather-fix](https://github.com/sov87/larp-weather-fix) fixes weather that missions and scripts lock and never release, plus a season that follows story progress. It doesn't touch the precipitation presets, so rainy weather still doesn't rain with it alone. The two fixes work well together: when sov87's is on, this one leaves held weather to it by itself.

Both can change the season, though, so let sov87's fix handle that and start this one with:

```
weather-fix.cmd -Season game
```

This fix then only repairs the rain presets and leaves the season to the game and sov87's story sync.

## Files

| File | What it is |
|---|---|
| `weather-fix.cmd` | The one to double-click. |
| `dll/` | The DLL mod's source (`rain-fix.dll` is in Releases). |
| `weather-probe.ps1` | The script that does the work. You can also run it on its own for read-only watching, schedule dumps, etc. (see the header comment). |

## Credits

The game addresses were found with the help of the `rvas.json` from the Menyoo DX12 trainer (MIT).

## License

[MIT](LICENSE). Not affiliated with the game's publisher or the larp layer's authors. Use at your own risk.
