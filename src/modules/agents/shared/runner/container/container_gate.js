const { once } = require("node:events");
const { lookup } = require("node:dns/promises");
const http = require("node:http");
const net = require("node:net");
const os = require("node:os");
const { pipeline } = require("node:stream");

const ENCRYPTED_WEB_PORT = 443;
const CONNECT_LIMIT_MILLISECONDS = 10_000;
const TUNNEL_OPENED = "HTTP/1.1 200 Connection Established\r\n\r\n";
const HOST_REFUSED =
  "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const HOST_UNREACHABLE =
  "HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const PRIVATE_RANGES = [
  ["0.0.0.0", 8],
  ["10.0.0.0", 8],
  ["100.64.0.0", 10],
  ["127.0.0.0", 8],
  ["169.254.0.0", 16],
  ["172.16.0.0", 12],
  ["192.0.0.0", 24],
  ["192.168.0.0", 16],
  ["198.18.0.0", 15],
  ["224.0.0.0", 3],
];

const allowedHosts = process.argv.slice(1);
const privateAddresses = new net.BlockList();
for (const [firstAddress, prefixLength] of PRIVATE_RANGES) {
  privateAddresses.addSubnet(firstAddress, prefixLength);
}

function findAllowedHost(requestedSite) {
  for (const allowedHost of allowedHosts) {
    const allowedSite = `${allowedHost}:${ENCRYPTED_WEB_PORT}`;
    if (allowedSite.toLowerCase() === requestedSite.toLowerCase()) {
      return allowedHost;
    }
  }
  return undefined;
}

async function findPublicAddresses(host) {
  const publicAddresses = [];
  for (const { address, family } of await lookup(host, { all: true })) {
    if (family === 4 && !privateAddresses.check(address)) {
      publicAddresses.push(address);
    }
  }
  return publicAddresses;
}

async function connectToSite(host) {
  const signal = AbortSignal.timeout(CONNECT_LIMIT_MILLISECONDS);
  for (const address of await findPublicAddresses(host)) {
    const site = net.connect({
      host: address,
      port: ENCRYPTED_WEB_PORT,
      allowHalfOpen: true,
    });
    try {
      await once(site, "connect", { signal });
      return site;
    } catch {
      site.destroy();
    }
  }
  throw new Error(`no public address of ${host} answers`);
}

function answerAndClose(client, answer) {
  client.write(answer);
  client.destroySoon();
}

async function openTunnel(request, client, firstBytes) {
  client.on("error", () => client.destroy());
  const host = findAllowedHost(request.url);
  if (host === undefined) {
    answerAndClose(client, HOST_REFUSED);
    return;
  }

  let site;
  try {
    site = await connectToSite(host);
  } catch {
    answerAndClose(client, HOST_UNREACHABLE);
    return;
  }

  client.write(TUNNEL_OPENED);
  site.write(firstBytes);
  pipeline(client, site, client, () => client.destroy());
}

function refuseOrdinaryRequest(request, response) {
  response.writeHead(403, { Connection: "close" }).end();
}

function findOwnAddress() {
  const addresses = Object.values(os.networkInterfaces()).flat();
  const ownAddress = addresses.find(
    ({ family, internal }) => family === "IPv4" && !internal,
  );
  return ownAddress.address;
}

const gate = http.createServer(refuseOrdinaryRequest);
gate.on("connect", openTunnel);
gate.listen(0, findOwnAddress(), () => {
  const { address, port } = gate.address();
  console.log(`${address}:${port}`);
});
