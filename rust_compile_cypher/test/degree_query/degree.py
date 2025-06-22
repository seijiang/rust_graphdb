import math

def fun(str_num):
    before_e = float(str_num.split('e')[0])
    sign = str_num.split('e')[1][:1]
    after_e = int(str_num.split('e')[1][1:])

    if sign == '+':
        float_num = before_e * math.pow(10, after_e)
    elif sign == '-':
        float_num = before_e * math.pow(10, -after_e)
    else:
        float_num = None
        print('error: unknown sign')
    return float_num


def calculate(path,head):
    f1=open(path,'r')

    parser_time=0.0
    visitor_time=0.0
    exeplan_build_time=0.0
    execute_time=0.0
    total_time=0.0
    i=0
    for line in f1.readlines():
        if i%6<5:
            time=line.split(":")[1]
            if time.endswith("\n"):
                time=time[:-1]
            if "e" in time:
                time=fun(time)
            if i%6==0:
                parser_time+=float(time)
                
            elif i%6==1:
                visitor_time+=float(time)
            elif i%6==2:
                exeplan_build_time+=float(time)
            elif i%6==3:
                execute_time+=float(time)
            elif i%6==4:
                total_time+=float(time)   
        i+=1
                
    f_res=open("./result.txt",'a')
    f_res.write(head+":\n")
    print("visitor_time",visitor_time/5)
    f_res.write("\tparse_time:"+str(parser_time/5)+"\n")
    f_res.write("\tvisitor_time:"+str(visitor_time/5)+"\n")
    f_res.write("\texeplan_build_time:"+str(exeplan_build_time/5)+"\n")
    f_res.write("\texecute_time:"+str(execute_time/5)+"\n")
    f_res.write("\ttotal_time:"+str(total_time/5)+"\n\n")
    
if __name__ == "__main__":
    print(fun('1.596312e-06'))
    calculate("./one_degree.txt","one degree Rust")
    calculate("./one_degree_tu.txt","one degree TuGraph")
    calculate("./two_degree.txt","two degree Rust")
    calculate("./two_degree_tu.txt","two degree TuGraph")
    calculate("./three_degree.txt","three degree Rust")
    calculate("./three_degree_tu.txt","three degree TuGraph")
