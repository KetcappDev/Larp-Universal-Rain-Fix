# How to use

## Requirements

- Windows 10/11, which already has PowerShell.
- The console game, **build 1.0.2.1**, running through the **larp** layer or any fork of it (`larp.exe`, or `-Process <name>` if your fork renamed it).

## Quick start

1. Download this repo (**Code → Download ZIP**) and unzip it anywhere, for example next to your game.
2. Double-click **`weather-fix.cmd`**. You can do this before or after starting the game; it waits for the game.
3. Pick a season:

   | Key | Season | Notes |
   |---|---|---|
   | **Enter** / 1 | Regular | follows the in-game month (default) |
   | 2 | Summer | very rainy |
   | 3 | Autumn | very rainy |
   | 4 | Spring | rainy |
   | 5 | Winter | the driest |

4. **Longer rain?** Press `Y` for showers that last hours, or `N`/Enter to keep the game's short showers.
5. Start the game if it isn't running yet. Once it finds the game, the window turns into a live weather dashboard.
6. **Leave the window open while you play.** It closes when the game closes.

That's it. Nothing on disk is changed, so closing the game undoes everything.

> Loading a save resets the season to the save's own value. Keep the window open and it puts your choice back.

## Skip the questions

Pass options to the `.cmd`, from a shortcut or a terminal:

```
weather-fix.cmd -Season summer -Wetter
```

| Option | What it does |
|---|---|
| `-Season winter\|spring\|summer\|autumn` | lock the weather to that season |
| `-Season calendar` | follow the in-game month (Dec–Feb winter, Mar–May spring, Jun–Aug summer, Sep–Nov autumn) |
| `-Season game` | leave the season alone, fix only the missing rain |
| `-Wetter` | longer rain (stays on until the game restarts) |
| `-KeepHeld` | leave weather a mission or script left held alone (otherwise it's let go 15 s after the mission, or after 2 minutes) |
| `-Process <name>` | the layer's exe name without `.exe`, for forks that renamed `larp.exe` |
| `-Launch <file or folder>` | start the game's launcher (e.g. `play.cmd`) after the questions |

To start the game and the fix together, make a shortcut like this:

```
weather-fix.cmd -Launch "C:\path\to\your\game\play.cmd"
```

## Advanced: the PowerShell script alone

```
powershell -ExecutionPolicy Bypass -File weather-probe.ps1              # watch only, changes nothing
powershell -ExecutionPolicy Bypass -File weather-probe.ps1 -Fix -Rain   # fix, then make today rain (to test it; load a save to undo)
powershell -ExecutionPolicy Bypass -File weather-probe.ps1 -Release     # let go of weather a mission or script holds
powershell -ExecutionPolicy Bypass -File weather-probe.ps1 -Schedule    # write the whole weather schedule to the log
```

Everything is also written to `weather-probe.log` next to the script.

## Troubleshooting

| Message / problem | Fix |
|---|---|
| `waiting for larp.exe...` forever | Start the game. If your fork's exe has another name, use `-Process <name>`. |
| `cannot open larp.exe` | Run the fix as the same Windows user as the game. If the game runs as admin, run the fix as admin too. |
| `the game was not found in larp.exe after 2 minutes` | The game didn't finish loading within 2 minutes, or your fork runs the game under another exe name. Run it again once you're in-game, or use `-Process <name>`. Nothing was changed. |
| Window flashes and closes | Run it from a terminal (`cmd`, then `weather-fix.cmd`) to see the error. |
| Antivirus warning | The script reads and writes the game's memory, which some antivirus tools flag. The source is all in `weather-probe.ps1` if you want to check it. |
| Still dry | It's probably a dry day in the season's plan. Try Summer, or run with `-Fix -Rain` to make today rain and check that it works. Forcing a weather with a trainer changes the sky but never rains: rain only comes through the day plan. |

## Uninstall

Delete the folder.
