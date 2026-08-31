#pragma once

#ifdef __cplusplus
extern "C" {
#endif

// uart
void ego_uart_put(unsigned char byte);
void ego_uart_put_str(const char* string);
void ego_uart_put_u32(unsigned int value);

// sim
void ego_sim_exit(unsigned char code);

// timer
unsigned int ego_timer_cycles(void);

// alloc
void* ego_alloc_alloc(unsigned int size);
void ego_alloc_free(void* pointer);

#ifdef __cplusplus
}
#endif
