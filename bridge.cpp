#include "dsp/plugin_api_v1.h"
extern "C" plugin_api_v2_t* move_plugin_init_v2(const host_api_v1_t*);
static auto api(){return move_plugin_init_v2(nullptr);}
extern "C" {
void* jv_create(const char* root){return api()->create_instance(root,nullptr);}
void jv_destroy(void* p){api()->destroy_instance(p);}
void jv_render(void* p,short* out,int n){api()->render_block(p,out,n);}
void jv_midi(void* p,const unsigned char* msg){api()->on_midi(p,msg,3,2);}
void jv_set(void* p,const char* key,const char* val){api()->set_param(p,key,val);}
int jv_get(void* p,const char* key,char* out,int size){return api()->get_param(p,key,out,size);}
}
