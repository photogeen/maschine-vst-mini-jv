// Link against target/engine/libjv.a. Arguments: private module root and expected SR numbers (20 = RD-500).
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <unistd.h>
#include <cassert>
extern "C" {
void* jv_create(const char*);
void jv_destroy(void*);
void jv_set(void*,const char*,const char*);
int jv_get(void*,const char*,char*,int);
}
int main(int argc,char** argv){
 auto p=jv_create(argv[1]);assert(p);
 char buf[16384]={};
 auto get=[&](const char* key){buf[0]=0;jv_get(p,key,buf,sizeof buf);return buf;};
 for(int i=0;i<2000&&!atoi(get("loading_complete"));++i)usleep(10000);
 assert(atoi(get("loading_complete"))==1);
 assert(atoi(get("bank_count"))==argc+1);
 for(int i=2;i<argc;++i){
  int id=atoi(argv[i])+2;
  char value[8];snprintf(value,sizeof value,"%d",id);
  jv_set(p,"bank_select",value);
  assert(atoi(get("bank_select"))==id);
  const char* name=get("bank_name");
  assert(id==22?!strncmp(name,"RD500",5):atoi(name)==id-2);
  jv_set(p,"local_patch","3");
  assert(atoi(get("local_patch"))==3);
  usleep(100000);
  char state[16384];snprintf(state,sizeof state,"%s",get("state"));
  assert(strstr(state,"cc_bank"));
  jv_set(p,"bank_select","0");jv_set(p,"state",state);
  assert(atoi(get("bank_select"))==id);
  assert(atoi(get("local_patch"))==3);
 }
 printf("%d cards, %s patches, selection and restore OK\n",argc-2,get("preset_count"));
 jv_destroy(p);
}
