package main

import (
	"fmt"
	"os"

	kdspeak "github.com/kdjayakody/kdspeak/bindings/go"
)

func main() {
	if len(os.Args) != 5 {
		fmt.Fprintln(os.Stderr, "usage: example MODEL CONFIG TEXT OUT.wav")
		os.Exit(2)
	}
	model, config, text, out := os.Args[1], os.Args[2], os.Args[3], os.Args[4]
	if _, err := os.Stat(model); err != nil {
		fmt.Fprintf(os.Stderr, "skip: voice files not found (%s)\n", model)
		return
	}
	if _, err := os.Stat(config); err != nil {
		fmt.Fprintf(os.Stderr, "skip: voice files not found (%s)\n", config)
		return
	}
	engine, err := kdspeak.New(model, config)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	defer engine.Close()
	wav, err := engine.Synthesize(text)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	if err := os.WriteFile(out, wav, 0o644); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
