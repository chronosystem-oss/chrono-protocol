/*
 * chrono-protocol
 * serve.mjs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

// Loopback development server only. Serves the selected built SDK and example.
import {createServer} from 'node:http';
import {readFile,realpath} from 'node:fs/promises';
import {resolve,sep,extname} from 'node:path';
import {fileURLToPath} from 'node:url';
const sdk = await realpath(process.argv[2] ?? '../../packages/web');
await readFile(resolve(sdk,'src/index.js'));
await readFile(resolve(sdk,'wasm/chrono_protocol_web_bg.wasm'));
const example = fileURLToPath(new URL('.', import.meta.url));
const mime={'.html':'text/html; charset=utf-8','.js':'text/javascript','.mjs':'text/javascript','.wasm':'application/wasm'};
const server=createServer(async(req,res)=>{
  try {
    const route=decodeURIComponent(new URL(req.url,'http://localhost').pathname);
    const isSDK=route.startsWith('/sdk/');
    const root=await realpath(isSDK?sdk:example);
    const suffix=isSDK?route.slice(5):route==='/'?'index.html':route.slice(1);
    const path=await realpath(resolve(root,suffix));
    if(!path.startsWith(root+sep)) { res.writeHead(403).end(); return; }
    let data=await readFile(path);
    if(/\.(?:m?js)$/.test(path)) {
      data=Buffer.from(data.toString().replace(/(['"])libsodium-wrappers-sumo\1/g,"'/sdk/node_modules/libsodium-wrappers-sumo/dist/modules-sumo-esm/libsodium-wrappers.mjs'")
        .replace(/(['"])libsodium-sumo\1/g,"'/sdk/node_modules/libsodium-sumo/dist/modules-sumo-esm/libsodium-sumo.mjs'"));
    }
    res.setHeader('Content-Type',mime[extname(path)]??'application/octet-stream');
    res.setHeader('X-Content-Type-Options','nosniff');
    res.setHeader('Cache-Control','no-store');
    res.end(data);
  } catch {res.writeHead(404).end();}
});
server.listen(Number(process.env.PORT??8787),'127.0.0.1',()=>console.log(`Local dummy example: http://127.0.0.1:${server.address().port}`));
