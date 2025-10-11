#!/bin/bash

echo
echo "dijkstra"
echo "by ShadowNetter"
echo
echo "cloning into repo..."
git clone https://github.com/ShadowNetter-Official/dijkstra
cd dijkstra
echo "done"
echo "installing..."
cargo build --release
cp target/release/dijkstra ~/.cargo/bin/
echo "done"
echo
echo "to uninstall do: "
echo "rm ~/.cargo/bin/dijkstra"
echo
