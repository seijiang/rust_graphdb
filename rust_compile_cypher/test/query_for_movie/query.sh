CURRENT_DIR=$(cd $(dirname $0); pwd)
cd $CURRENT_DIR
cd ../../
mkdir test/query_for_movie/output
./target/debug/rust_compile_cypher -c test/query_for_movie/e1.txt
cp output/record.txt test/query_for_movie/output/e1_output.txt
./target/debug/rust_compile_cypher -c test/query_for_movie/e2.txt
cp ./output/record.txt test/query_for_movie/output/e2_output.txt
./target/debug/rust_compile_cypher -c test/query_for_movie/e3.txt
cp ./output/record.txt test/query_for_movie/output/e3_output.txt
./target/debug/rust_compile_cypher -c test/query_for_movie/e4.txt
cp ./output/record.txt test/query_for_movie/output/e4_output.txt
./target/debug/rust_compile_cypher -c test/query_for_movie/e5.txt
cp ./output/record.txt test/query_for_movie/output/e5_output.txt
./target/debug/rust_compile_cypher -c test/query_for_movie/e6.txt
cp ./output/record.txt test/query_for_movie/output/e6_output.txt
./target/debug/rust_compile_cypher -c test/query_for_movie/e7.txt
cp ./output/record.txt test/query_for_movie/output/e7_output.txt