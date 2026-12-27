/* Hardware SIM readers and the Internet phone link are not used by dct3-host. The engine's web
 * build drops these calls with __EMSCRIPTEN__; a native build links these no-op versions. */
#include <stdint.h>

struct GsmLivePeer;
int sim_bridge_open(const char *dev) { (void)dev; return -1; }
void sim_bridge_close(int fd) { (void)fd; }
int sim_bridge_activate(int fd, uint8_t *atr, int *atr_len) { (void)fd; (void)atr; (void)atr_len; return -1; }
int sim_bridge_deactivate(int fd) { (void)fd; return -1; }
int sim_bridge_apdu(int fd, const uint8_t hdr[5], int dir, const uint8_t *data_in, int data_in_len,
                    uint8_t *data_out, int *out_len, uint8_t *sw1, uint8_t *sw2) {
    (void)fd; (void)hdr; (void)dir; (void)data_in; (void)data_in_len;
    (void)data_out; (void)out_len; (void)sw1; (void)sw2;
    return -1;
}
int gsm_live_peer_link_flush_busy_out(struct GsmLivePeer *peer) { (void)peer; return 0; }
