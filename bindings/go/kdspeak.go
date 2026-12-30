// Package kdspeak calls the KDSpeak C ABI. Synthesis stays on this machine.
package kdspeak

/*
#cgo LDFLAGS: -lkdspeak
#cgo linux LDFLAGS: -ldl -lm
#include <stdint.h>
#include <stdlib.h>

typedef struct KdspeakHandle KdspeakHandle;

KdspeakHandle *kdspeak_new(const uint8_t *model, size_t model_len, const char *config);
void kdspeak_free(KdspeakHandle *handle);
const char *kdspeak_last_error(const KdspeakHandle *handle);
int kdspeak_synthesize(KdspeakHandle *handle, const char *text, uint8_t **wav, size_t *wav_len);
void kdspeak_free_bytes(uint8_t *wav, size_t wav_len);
*/
import "C"

import (
	"fmt"
	"os"
	"unsafe"
)

// Engine holds a loaded voice.
type Engine struct {
	handle *C.KdspeakHandle
}

// New loads a Piper voice from local model and config paths.
func New(modelPath, configPath string) (*Engine, error) {
	model, err := os.ReadFile(modelPath)
	if err != nil {
		return nil, err
	}
	config, err := os.ReadFile(configPath)
	if err != nil {
		return nil, err
	}
	cConfig := C.CString(string(config))
	defer C.free(unsafe.Pointer(cConfig))
	var ptr *C.uint8_t
	if len(model) > 0 {
		ptr = (*C.uint8_t)(unsafe.Pointer(&model[0]))
	}
	handle := C.kdspeak_new(ptr, C.size_t(len(model)), cConfig)
	if handle == nil {
		return nil, fmt.Errorf("could not load the voice")
	}
	return &Engine{handle: handle}, nil
}

// Synthesize returns WAV bytes for text.
func (e *Engine) Synthesize(text string) ([]byte, error) {
	if e == nil || e.handle == nil {
		return nil, fmt.Errorf("engine is closed")
	}
	cText := C.CString(text)
	defer C.free(unsafe.Pointer(cText))
	var wav *C.uint8_t
	var wavLen C.size_t
	if C.kdspeak_synthesize(e.handle, cText, &wav, &wavLen) != 0 {
		msg := C.kdspeak_last_error(e.handle)
		if msg != nil {
			return nil, fmt.Errorf("%s", C.GoString(msg))
		}
		return nil, fmt.Errorf("synthesis failed")
	}
	defer C.kdspeak_free_bytes(wav, wavLen)
	return C.GoBytes(unsafe.Pointer(wav), C.int(wavLen)), nil
}

// Close frees the native handle.
func (e *Engine) Close() {
	if e != nil && e.handle != nil {
		C.kdspeak_free(e.handle)
		e.handle = nil
	}
}
