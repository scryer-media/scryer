#include <mach/mach.h>
#include <sys/resource.h>
double rss(void){
 mach_task_basic_info_data_t info;
 mach_msg_type_number_t n=MACH_TASK_BASIC_INFO_COUNT;
 if(task_info(mach_task_self(),MACH_TASK_BASIC_INFO,(task_info_t)&info,&n)!=KERN_SUCCESS)return -1;
 return info.resident_size/1048576.;
}
double cpu(void){
 struct rusage r;getrusage(RUSAGE_SELF,&r);
 return (r.ru_utime.tv_sec+r.ru_stime.tv_sec)*1000.+(r.ru_utime.tv_usec+r.ru_stime.tv_usec)/1000.;
}
