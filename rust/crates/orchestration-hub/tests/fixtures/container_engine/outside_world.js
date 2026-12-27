const dns = require("node:dns/promises");
const fs = require("node:fs");
const net = require("node:net");
const os = require("node:os");

const LOOPBACK = "127.0.0.1";
const ANSWERING_ADDRESS = "203.0.113.10";
const CLOSED_PORT = 1;
const HOST_NAME = /^[a-z0-9.-]+$/i;
const { OUTSIDE_LINK, OUTSIDE_NAMES, OUTSIDE_VISITS } = process.env;
const addressesByName = JSON.parse(OUTSIDE_NAMES ?? "{}");
const connect = net.connect;

os.networkInterfaces = () => ({
  gate: [{ address: LOOPBACK, family: "IPv4", internal: false }],
});

function recordVisit(visited) {
  fs.appendFileSync(OUTSIDE_VISITS, `${visited}\n`);
}

function findAddresses(name) {
  if (net.isIP(name)) {
    return [name];
  }
  if (!HOST_NAME.test(name)) {
    throw new Error(`${name} is no host name`);
  }
  return addressesByName[name] ?? [ANSWERING_ADDRESS];
}

dns.lookup = async (name) => {
  recordVisit(name);
  return findAddresses(name).map((address) => ({
    address,
    family: net.isIP(address),
  }));
};

const echoingSite = net.createServer({ allowHalfOpen: true }, (visitor) => {
  visitor.on("error", () => visitor.destroy());
  visitor.pipe(visitor);
});
echoingSite.listen(0, LOOPBACK);

net.connect = (options) => {
  recordVisit(`${options.host}:${options.port}`);
  const isLinked = OUTSIDE_LINK === undefined || fs.existsSync(OUTSIDE_LINK);
  const answers = isLinked && options.host === ANSWERING_ADDRESS;
  const port = answers ? echoingSite.address().port : CLOSED_PORT;
  return connect({ ...options, host: LOOPBACK, port });
};
