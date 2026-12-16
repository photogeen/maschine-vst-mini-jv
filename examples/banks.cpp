#include "dsp/plugin_api_v1.h"
#include <cstdio>
#include <cstdlib>
#include <unistd.h>
#include <algorithm>
#include <string>
extern "C" plugin_api_v2_t* move_plugin_init_v2(const host_api_v1_t*);
int main(int argc,char** argv){
 if(argc!=2)return 2;
 auto api=move_plugin_init_v2(nullptr);
 auto p=api->create_instance(argv[1],nullptr);
 if(!p)return 1;
 auto get=[&](const char* k){char buf[256]={};api->get_param(p,k,buf,255);return std::string(buf);};
 auto set=[&](const char* k,int v){api->set_param(p,k,std::to_string(v).c_str());};
 for(int i=0;i<600&&get("loading_complete")!="1";i++)usleep(50000);
 printf("READY %s %s banks %s slots\n",get("loading_status").c_str(),get("bank_count").c_str(),get("preset_count").c_str());fflush(stdout);
 if(get("bank_count")!="23" ||get("preset_count")!="4325"){api->destroy_instance(p);return 3;}
 short audio[256];
 auto play=[&](int note){
  unsigned char msg[]={0x90,(unsigned char)note,105};
  api->on_midi(p,msg,3,2);
  int peak=0;
  for(int j=0;j<90;j++){
   api->render_block(p,audio,128);
   for(auto sample:audio)peak=std::max(peak,std::abs((int)sample));
   usleep(2900);
  }
  msg[0]=0x80;msg[2]=0;api->on_midi(p,msg,3,2);
  return peak;
 };
 int failed=0;
 for(int bank=0;bank<25;bank++){
  int b=std::min(bank,22),patch=bank>22?(bank-22)*64:0;
  auto serial=get("patch_serial");
  if(bank<23)set("bank_select",b);else set("local_patch",patch);
  if(bank)for(int i=0;i<300 && get("patch_serial")==serial;i++)usleep(10000);
  if(bank&&get("patch_serial")==serial)failed++;
  for(int j=0;j<600&&get("card_ready")!="1";j++)usleep(10000);
  for(int i=0;i<80;i++){api->render_block(p,audio,128);usleep(2900);}
  int peak=play(60);
  if(peak<10)peak=play(48);
  printf("BANK %d %s %s %s peak %d\n",b,get("bank_name").c_str(),get("local_patch").c_str(),get("patch_name").c_str(),peak);fflush(stdout);
  if(get("bank_select")!=std::to_string(b)||get("local_patch")!=std::to_string(patch)||peak<10)failed++;
 }
 api->destroy_instance(p);return failed?4:0;
}
