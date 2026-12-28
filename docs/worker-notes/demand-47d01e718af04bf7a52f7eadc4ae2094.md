Task: build and test NuGet package RiceMath.Sequences (build only, no publish).
- Added csharp/pack.sh (from the task text; replays all csharp/tests/*.cs, since Program.cs needs the other files).
- Replaced .github/workflows/nuget.yml with the given text (no publish job, no key).
- csproj: Authors Kevin J. Rice, tags, NativeStaging renamed NativeDir.
- tools/gate.sh C# pack step now runs `bash csharp/pack.sh`.
- README: pack and workflow text updated.
- Bash was denied for later commands: no chmod +x, no git rm of the old csharp/tools/{pack.sh,replay_package.sh,check_nuget.py} (now unreferenced), and no test run.
