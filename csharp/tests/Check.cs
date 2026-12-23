namespace RiceMath.UnitsGlue.Tests;

internal sealed class CheckFailed(string message) : Exception(message);

internal static class Check
{
    public static void That(bool condition, string message)
    {
        if (!condition) throw new CheckFailed(message);
    }
}
