start: fix C# Measured missing (CS0246) in csharp/tests/MeasuredReplay.cs
cause: same-version package stale in global nuget cache; restore now uses private --packages dir
verified: package replay passes with private packages dir; committing
