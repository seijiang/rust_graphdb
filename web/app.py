
from flask import Flask,session,render_template,request,redirect,url_for,Response
from werkzeug.utils import secure_filename
from gevent import pywsgi
import os,tempfile,subprocess,shutil
import json
app = Flask(__name__)
app.secret_key = "GraphDB"
app.config['query_process'] = None
app.config['import_process'] = None
app.config["graph_list"]=list()
for dir in os.listdir("../rust_pgschema/lmdb_data"):
    app.config["graph_list"].append(dir)
if len(app.config["graph_list"])>0:
    app.config["graph_name"]=app.config["graph_list"][0]
else:
    app.config["graph_name"]=""
app.config["import_graph_name"]=""

def update_graph_list():
    app.config["graph_list"]=list()
    for dir in os.listdir("../rust_pgschema/lmdb_data"):
        app.config["graph_list"].append(dir)
        
def upload_file(graph_name,filename,file):
    data_path="../rust_pgschema/data/" + graph_name
    if not os.path.exists(data_path):
        os.mkdir(data_path)
        os.mkdir(data_path+"/csv")
        os.mkdir(data_path+"/schema")
    if filename[-4:]==".csv":
        f=open(data_path+"/csv/"+filename,'w')
        f.write(file.decode('utf-8'))
        return True
    elif filename[-4:]==".txt":
        f=open(data_path+"/schema/"+filename,'w')
        f.write(file.decode('utf-8'))
        return True
    else:
        return False

def delete_graph(graph_name):
    if os.path.exists("../rust_pgschema/data/" + graph_name):
        try:
            shutil.rmtree("../rust_pgschema/data/" + graph_name)
        except:
            return -1
    if os.path.exists("../rust_pgschema/lmdb_data/" + graph_name):
        try:
            shutil.rmtree("../rust_pgschema/lmdb_data/" + graph_name)
        except:
            return -1
    return 0

def stop_query_process():
    if app.config['query_process'] is not None:
        # 终止进程
        try:
            app.config['query_process'].kill()
        except:
            print("终止query进程失败")
        app.config['query_process'] = None
        print('query进程已终止')
    else:
        print('没有正在运行的query进程')

def stop_import_process():
    if app.config['import_process'] is not None:
        # 终止进程
        try:
            app.config['import_process'].kill()
        except:
            print("终止import进程失败")
        app.config['import_process'] = None
        print('import进程已终止')
    else:
        print('没有正在运行的import进程')

@app.route('/',methods=['GET','POST'])
def index():
    update_graph_list()
    if len(app.config["graph_list"])>0:
        app.config["graph_name"]=app.config["graph_list"][0]
    stop_query_process()
    stop_import_process()
    if request.method == 'POST':
        if 'enter' in request.form:
            return redirect(url_for("query"))
    return render_template('index.html')

@app.route('/query',methods=['GET','POST'])
def query():
    labels=list()
    content=list()
    update_graph_list()
    stop_query_process()
    stop_import_process()
    if request.method == 'POST':
        stop_query_process()
        stop_import_process()
        if 'query' in request.form:
            input_text = request.form.get('cypher')
            app.config["graph_name"]=request.form.get('graph')
            if app.config["graph_name"]==None or len(app.config["graph_name"])==0:
                return '<script>alert("图名不可为空");location.href="/query";</script>'
            # if len(input_text)==0:
            #     return '<script>alert("输入不可为空");location.href="/query";</script>'
            #socketio.start_background_task(target=execute_subprocess, html_file='querying.html',input_text=input_text)
            app.config['query_process']=subprocess.Popen(["./target/debug/rust_compile_cypher", "-c",input_text,"-g",app.config["graph_name"]],cwd="../rust_compile_cypher", stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            stdout, stderr = app.config['query_process'].communicate()
            stdout=stdout.decode('utf-8')
            stderr=stderr.decode('utf-8')
            if len(input_text)==0:
                input_text="小朋友,输入不可以为空哦,重新试一次吧"
                return render_template('query_failed.html',stderr="",cypher_input=input_text,graph_list=app.config["graph_list"],graph_name=app.config["graph_name"])
            if len(stderr)>0:
                return render_template('query_failed.html',stderr=stderr,cypher_input=input_text,graph_list=app.config["graph_list"],graph_name=app.config["graph_name"])
            f=open("../rust_compile_cypher/output/record.txt")
            labels=f.readline().split("|")
            for line in f.readlines():
                line=line.split("|")
                content.append(line)
            stdout=stdout.split("\n")
            time=stdout[len(stdout)-2].split(":")[1]   
            return render_template('query_succeed.html',cypher=input_text,labels=labels,content=content,record_num=len(content),time=time,graph_list=app.config["graph_list"],graph_name=app.config["graph_name"])
    return render_template('query.html',graph_list=app.config["graph_list"],graph_name=app.config["graph_name"])

# def execute_subprocess(html_file,input_text):
#     # 在子进程中运行脚本
#     result=subprocess.run(["./target/debug/rust_compile_cypher", "-c",input_text],cwd="../rust_compile_cypher", stdout=subprocess.PIPE, stderr=subprocess.PIPE)
#     # 渲染新的HTML文件
#     query_out=result.stdout.decode('utf-8')
#     query_err=result.stderr.decode('utf-8')
#     new_html = render_template(html_file)
#     # 通过Socket连接将新的HTML结果发送给客户端浏览器
#     socketio.emit('update_html', {'html': new_html})

@app.route('/import',methods=['GET','POST'])
def import_():
    update_graph_list()
    stop_query_process()
    stop_import_process()
    if request.method == 'POST':
        stop_query_process()
        stop_import_process()
        if 'import' in request.form:
            app.config["import_graph_name"]=request.form.get('graph')
            uploaded_file = request.files['json']
            file_contents = uploaded_file.read()
            # print(json_data)
            if len(file_contents)==0:
                return '<script>alert("导入文件不可为空");location.href="/import";</script>'
            elif uploaded_file.filename[-5:]!=".json":
                return '<script>alert("导入需要json文件");location.href="/import";</script>'
            overwrite=request.form.get('overwrite')
            if len(overwrite)==0:
                overwrite="false"
            app.config['import_process']=subprocess.Popen(["./target/debug/antlr_pgschema", "-o",overwrite,"-c",file_contents],cwd="../rust_pgschema", stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            update_graph_list()
            stdout, stderr = app.config['import_process'].communicate()
            stdout=stdout.decode('utf-8').split("\n")[:len(stdout)-1]
            stderr=stderr.decode('utf-8')
            if len(stderr)>0:
                return render_template('import_failed.html',title="Import Failed",stderr=stderr.split("\n")[:len(stderr)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
            return render_template('import_succeed.html',title="Import Succeeded",stdout=stdout,graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
        elif 'delete' in request.form:
            app.config["import_graph_name"]=request.form.get('graph')
            if app.config["import_graph_name"]==None or len(app.config["import_graph_name"])==0:
                return '<script>location.href="/import";</script>'
            if app.config["import_graph_name"] not in app.config["graph_list"]:
                stderr="子图"+app.config["import_graph_name"]+"不存在"
                return '<script>location.href="/import";</script>'
            stderr="删除子图"+app.config["import_graph_name"]+"失败"
            stdout="删除子图"+app.config["import_graph_name"]+"成功"
            confirmed = request.form.get('confirm')
            if confirmed == 'True':
                if delete_graph(app.config["import_graph_name"])==-1:
                    update_graph_list()
                    return render_template('import_failed.html',title="Delete Failed",stderr=stderr.split("\n")[:len(stderr)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
                else:
                    update_graph_list()
                    return render_template('import_succeed.html',title="Delete Succeeded",stdout=stdout.split("\n")[:len(stdout)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
        elif 'upload' in request.form:
            app.config["import_graph_name"]=request.form.get('graph')
            if app.config["import_graph_name"]==None or len(app.config["import_graph_name"])==0:
                return '<script>alert("子图名不可为空");location.href="/import";</script>'
            uploaded_files = request.files.getlist("load_file")
            filename_list=list()
            now_filename=""
            success=True
            has_csv=False
            has_txt=False
            for uploaded_file in uploaded_files:
                now_filename=secure_filename(uploaded_file.filename)
                file_contents = uploaded_file.read()
                if now_filename[-4:]!=".txt" and now_filename[-4:]!=".csv":
                    return '<script>alert("上传文件接受csv文件或schema的txt文件");location.href="/import";</script>'
                if upload_file(app.config["import_graph_name"],now_filename,file_contents)==True:
                    if now_filename[-4:]==".csv":
                        has_csv=True
                    if now_filename[-4:]==".txt":
                        has_txt=True
                    filename_list.append(now_filename)
                else:
                    success=False
                    break
            update_graph_list()
            if success:
                stdout="成功上传"+str(len(filename_list))+"个文件:\n"
                for filename in filename_list:
                    stdout+=filename+","
                if stdout[-1]==",":
                    stdout=stdout[:-1]+"\n"
                if has_txt:
                    stdout+="\ntxt文件保存至服务器端./data/"+app.config["import_graph_name"]+"/schema"+"文件夹下"
                if has_csv:
                    stdout+="\ncsv文件保存至服务器端./data/"+app.config["import_graph_name"]+"/csv"+"文件夹下"
                return render_template('import_succeed.html',title="Upload Succeeded",stdout=stdout.split("\n")[:len(stdout)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
            else:
                stderr=""
                if filename_list.len()>0:
                    stderr+="成功上传"+str(len(filename_list))+"个文件:\n"
                    for filename in filename_list:
                        stderr+=filename+","
                    stderr=stderr[:-1]+"\n"
                stderr+="上传文件"+now_filename+"失败\n"
                if has_txt:
                    stdout+="\ntxt文件保存至服务器端./data/"+app.config["import_graph_name"]+"/schema"+"文件夹下"
                if has_csv:
                    stdout+="\ncsv文件保存至服务器端./data/"+app.config["import_graph_name"]+"/csv"+"文件夹下"
                return render_template('import_failed.html',title="Upload failed",stderr=stderr.split("\n")[:len(stderr)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
        elif 'example' in request.form:
            app.config["import_graph_name"]=request.form.get('graph')
            if "MovieDemo" in app.config["graph_list"]:
                return render_template('import_failed.html',title="Import MovieDemo Failed",stderr="MovieDemo已经被加载,无需重复导入".split("\n"),graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
            app.config['import_process']=subprocess.Popen(["./target/debug/antlr_pgschema"],cwd="../rust_pgschema", stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            update_graph_list()
            stdout, stderr = app.config['import_process'].communicate()
            stdout=stdout.decode('utf-8')
            stderr=stderr.decode('utf-8')
            if len(stderr)>0:
                return render_template('import_failed.html',title="Import MovieDemo Failed",stderr=stderr.split("\n")[:len(stderr)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
            return render_template('import_succeed.html',title="Import MovieDemo Succeeded",stdout=stdout.split("\n")[:len(stdout)-1],graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])
    return render_template('import.html',graph_list=app.config["graph_list"],graph_name=app.config["import_graph_name"])


if __name__ == '__main__':
    # server = pywsgi.WSGIServer(('0.0.0.0',9013), app)
    # server.serve_forever()
    app.run(host = "0.0.0.0", port=9013,debug=True)