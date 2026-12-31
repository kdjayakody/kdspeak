using Kdspeak;

if (args.Length != 4)
{
    Console.Error.WriteLine("usage: example MODEL CONFIG TEXT OUT.wav");
    return 2;
}

var model = args[0];
var config = args[1];
if (!File.Exists(model) || !File.Exists(config))
{
    Console.Error.WriteLine($"skip: voice files not found ({model}, {config})");
    return 0;
}

using var engine = new Engine(model, config);
File.WriteAllBytes(args[3], engine.Speak(args[2]));
return 0;
