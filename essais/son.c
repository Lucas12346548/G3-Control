/* Outil d'essai du bouton « lien » : joue un son sur une sortie, ou mesure ce qui arrive sur une entrée.
   son jouer <partie du nom>            440 Hz, volume de l'application 100 %, 25 %, muet, 100 % (8 s chacun)
   son ecouter <partie du nom> <sec>    niveau reçu, une ligne par seconde
   son boucle <partie du nom> <sec>     pareil, sur ce qui est joué vers une sortie */
#define COBJMACROS
#define INITGUID
#include <windows.h>
#include <mmdeviceapi.h>
#include <audioclient.h>
#include <audiopolicy.h>
#include <functiondiscoverykeys_devpkey.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <wchar.h>

#define CHECK(x) do { HRESULT h = (x); if (FAILED(h)) { printf("erreur %08lx ligne %d\n", h, __LINE__); return 1; } } while (0)

static IMMDevice *device(EDataFlow flow, const wchar_t *part) {
    IMMDeviceEnumerator *e; IMMDeviceCollection *all; UINT n = 0;
    if (FAILED(CoCreateInstance(&CLSID_MMDeviceEnumerator, 0, CLSCTX_ALL, &IID_IMMDeviceEnumerator, (void **)&e))) return 0;
    if (FAILED(IMMDeviceEnumerator_EnumAudioEndpoints(e, flow, DEVICE_STATE_ACTIVE, &all))) return 0;
    IMMDeviceCollection_GetCount(all, &n);
    IMMDevice *found = 0;
    for (UINT i = 0; i < n; i++) {
        IMMDevice *d; IPropertyStore *s; PROPVARIANT v; PropVariantInit(&v);
        IMMDeviceCollection_Item(all, i, &d);
        IMMDevice_OpenPropertyStore(d, STGM_READ, &s);
        IPropertyStore_GetValue(s, &PKEY_Device_FriendlyName, &v);
        wprintf(L"  périphérique %ls : %ls\n", flow == eRender ? L"sortie" : L"entrée", v.pwszVal);
        if (!found && wcsstr(v.pwszVal, part)) found = d;
    }
    return found;
}

int wmain(int argc, wchar_t **argv) {
    setvbuf(stdout, 0, _IONBF, 0);
    CHECK(CoInitializeEx(0, COINIT_MULTITHREADED));
    int play = argc > 2 && !wcscmp(argv[1], L"jouer");
    if (argc < 3) return 2;
    int loop = !wcscmp(argv[1], L"boucle");
    IMMDevice *d = device(play || loop ? eRender : eCapture, argv[2]);
    if (!d) { printf("périphérique introuvable\n"); return 1; }
    IAudioClient *client;
    CHECK(IMMDevice_Activate(d, &IID_IAudioClient, CLSCTX_ALL, 0, (void **)&client));
    WAVEFORMATEX f = { 3, 2, 48000, 48000 * 8, 8, 32, 0 };   /* virgule flottante 32 bits */
    CHECK(IAudioClient_Initialize(client, AUDCLNT_SHAREMODE_SHARED, (loop ? AUDCLNT_STREAMFLAGS_LOOPBACK : 0) | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 10000000, 0, &f, 0));
    UINT32 size; CHECK(IAudioClient_GetBufferSize(client, &size));
    DWORD start = GetTickCount();
    if (play) {
        IAudioRenderClient *r; ISimpleAudioVolume *vol;
        CHECK(IAudioClient_GetService(client, &IID_IAudioRenderClient, (void **)&r));
        CHECK(IAudioClient_GetService(client, &IID_ISimpleAudioVolume, (void **)&vol));
        CHECK(IAudioClient_Start(client));
        double phase = 0; int step = -1;
        while (GetTickCount() - start < 32000) {
            int now = (GetTickCount() - start) / 8000;
            if (now != step) {
                step = now;
                CHECK(ISimpleAudioVolume_SetMasterVolume(vol, step == 1 ? 0.25f : 1.0f, 0));
                CHECK(ISimpleAudioVolume_SetMute(vol, step == 2, 0));
                printf("lecture : %s\n", step == 1 ? "25 %" : step == 2 ? "muet" : "100 %");
            }
            UINT32 used; CHECK(IAudioClient_GetCurrentPadding(client, &used));
            UINT32 n = size - used; BYTE *data;
            if (n) {
                CHECK(IAudioRenderClient_GetBuffer(r, n, &data));
                float *out = (float *)data;
                for (UINT32 i = 0; i < n; i++, phase += 2 * 3.14159265358979 * 440 / 48000) out[2 * i] = out[2 * i + 1] = 0.5f * (float)sin(phase);
                CHECK(IAudioRenderClient_ReleaseBuffer(r, n, 0));
            }
            Sleep(20);
        }
    } else {
        IAudioCaptureClient *c;
        CHECK(IAudioClient_GetService(client, &IID_IAudioCaptureClient, (void **)&c));
        CHECK(IAudioClient_Start(client));
        int seconds = argc > 3 ? _wtoi(argv[3]) : 10;
        double sum = 0; UINT64 count = 0; int second = 0;
        while (second < seconds) {
            Sleep(20);
            UINT32 packet;
            CHECK(IAudioCaptureClient_GetNextPacketSize(c, &packet));
            while (packet) {
                BYTE *data; UINT32 n; DWORD flags;
                CHECK(IAudioCaptureClient_GetBuffer(c, &data, &n, &flags, 0, 0));
                float *in = (float *)data;
                for (UINT32 i = 0; i < 2 * n; i++) { double x = flags & AUDCLNT_BUFFERFLAGS_SILENT ? 0 : in[i]; sum += x * x; }
                count += 2 * n;
                CHECK(IAudioCaptureClient_ReleaseBuffer(c, n));
                CHECK(IAudioCaptureClient_GetNextPacketSize(c, &packet));
            }
            if ((GetTickCount() - start) / 1000 > (DWORD)second) {
                printf("seconde %2d : %.3f\n", second, count ? sqrt(sum / count) : 0.0);
                sum = 0; count = 0; second++;
            }
        }
    }
    return 0;
}
