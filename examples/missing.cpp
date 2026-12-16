// Exercise the emulator's own no-ROM error path without opening an audio device.
#include "dsp/plugin_api_v1.h"
#include <cstdio>
#include <unistd.h>
extern "C" plugin_api_v2_t* move_plugin_init_v2(const host_api_v1_t*);
int main(){
 auto api=move_plugin_init_v2(nullptr);
 auto p=api->create_instance("./empty",nullptr);
 if(!p)return 1;
 char err[512]={};
 for(int i=0;i<200 && !api->get_error(p,err,sizeof(err));++i)usleep(10000);
 std::puts(err);
 short out[256]={};
 api->render_block(p,out,128);
 api->destroy_instance(p);
 for(auto x:out)if(x)return 2;
 return err[0]?0:3;
}
