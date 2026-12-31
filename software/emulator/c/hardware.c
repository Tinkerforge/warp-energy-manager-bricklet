#include "sim.h"
#include "sim_wem.h"

#include "configs/config.h"
#include "configs/config_io.h"
#include "configs/config_led.h"

#include "xmc_gpio.h"
#include "xmc_ccu4.h"

#include "bricklib2/warp/meter.h"
#include "bricklib2/warp/rs485.h"
#include "bricklib2/warp/wem/data_storage.h"
#include "bricklib2/warp/wem/eeprom.h"

#include "communication.h"
#include "io.h"
#include "led.h"

enum {
	SIM_INPUT_OPEN,
	SIM_INPUT_CLOSED,
	SIM_INPUT_CONTACTOR
};

typedef struct {
	bool contactor;
	bool relay;
	uint8_t led[3];
} HardwareState;

SIM_PERSISTENT uint8_t sim_inputs[2];

static bool sim_is_input_closed(uint8_t input) {
	if(input == SIM_INPUT_CONTACTOR) {
		return !XMC_GPIO_GetInput(IO_CONTACTOR_PIN);
	}

	return input == SIM_INPUT_CLOSED;
}

static void sim_update_pins(void) {
	sim_gpio_drive(IO_INPUT0_PIN, !sim_is_input_closed(sim_inputs[0]));
	sim_gpio_drive(IO_INPUT1_PIN, !sim_is_input_closed(sim_inputs[1]));
}

// Same order as in main.c

void sim_init(void) {
	communication_init();
	io_init();
	led_init();
	rs485_init();
	meter_init();
	eeprom_init();
	data_storage_init();
	sim_wem_init();
}

void sim_tick(void) {
	sim_update_pins();

	communication_tick();
	io_tick();
	led_tick();
	rs485_tick();
	meter_tick();
	sim_wem_tick();
	data_storage_tick();
}

void sim_get_state(HardwareState *state) {
	state->contactor = !XMC_GPIO_GetInput(IO_CONTACTOR_PIN);
	state->relay     = XMC_GPIO_GetInput(IO_OUTPUT_PIN);
	state->led[0]    = XMC_CCU4_SLICE_GetTimerCompareMatch(CCU41_CC40 + LED_R_CCU4_SLICE) * 100 / LED_PERIOD_VALUE;
	state->led[1]    = XMC_CCU4_SLICE_GetTimerCompareMatch(CCU41_CC40 + LED_G_CCU4_SLICE) * 100 / LED_PERIOD_VALUE;
	state->led[2]    = XMC_CCU4_SLICE_GetTimerCompareMatch(CCU41_CC40 + LED_B_CCU4_SLICE) * 100 / LED_PERIOD_VALUE;
}
