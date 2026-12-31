const files = require("node:fs");

const LOGIN_FOLDER = "/agon/login";
const RETURNED_ACCOUNT = "/agon/home/codex/auth.json";
const LARGEST_LOGIN = 64 * 1024;
const LONGEST_CLOCK_LEAD = 5 * 60 * 1000;
const OWNER_CLAIM = "https://api.openai.com/auth";
const TOKEN_NAMES = ["id_token", "access_token", "refresh_token"];
const OWNED_TOKENS = ["id_token", "access_token"];
const OWNER_ONLY = 0o600;
const { O_NOFOLLOW, O_NONBLOCK, O_RDONLY } = files.constants;

const actions = {
  "keep-text": (kept) => replaceFile(kept, readText(0)),
  "keep-account": (kept) => {
    replaceFile(kept, JSON.stringify(readAccount(RETURNED_ACCOUNT)));
  },
  "renew-account": renewAccount,
};

function readText(opened) {
  const text = files.readFileSync(opened, "utf8");
  if (text.length === 0 || text.length > LARGEST_LOGIN) {
    throw new Error("the login has no usable size");
  }
  return text;
}

function readAccount(path) {
  const opened = files.openSync(path, O_RDONLY | O_NOFOLLOW | O_NONBLOCK);
  try {
    const facts = files.fstatSync(opened);
    if (!facts.isFile() || facts.size > LARGEST_LOGIN) {
      throw new Error("the login is not a small plain file");
    }
    const account = JSON.parse(readText(opened));
    for (const name of TOKEN_NAMES) {
      if (typeof account?.tokens?.[name] !== "string") {
        throw new Error(`the login has no ${name}`);
      }
    }
    return account;
  } finally {
    files.closeSync(opened);
  }
}

function readTokenOwner(token) {
  const describedOwner = token.split(".")[1] ?? "";
  const claims = JSON.parse(Buffer.from(describedOwner, "base64url"));
  const owner = claims?.[OWNER_CLAIM];
  const accountId = owner?.chatgpt_account_id;
  if (typeof accountId !== "string" || accountId === "") {
    throw new Error("the login names no account");
  }
  return [accountId, owner.chatgpt_user_id ?? null, claims.sub ?? null];
}

function describeOwner(account) {
  const { tokens, OPENAI_API_KEY: apiKey } = account;
  const tokenOwners = [];
  for (const name of OWNED_TOKENS) {
    tokenOwners.push(readTokenOwner(tokens[name]));
  }
  const accountId = tokens.account_id ?? null;
  return JSON.stringify([tokenOwners, accountId, apiKey ?? null]);
}

function renewAccount(kept) {
  const keptAccount = readAccount(kept);
  const returned = readAccount(RETURNED_ACCOUNT);
  if (returned.last_refresh === keptAccount.last_refresh) {
    return;
  }
  if (describeOwner(returned) !== describeOwner(keptAccount)) {
    throw new Error("the login belongs to another account");
  }
  const renewedAt = Date.parse(returned.last_refresh);
  const isLater = renewedAt > Date.parse(keptAccount.last_refresh);
  if (!isLater || renewedAt > Date.now() + LONGEST_CLOCK_LEAD) {
    throw new Error("the login was not renewed just now");
  }

  const tokens = { ...keptAccount.tokens };
  for (const name of TOKEN_NAMES) {
    tokens[name] = returned.tokens[name];
  }
  const { last_refresh } = returned;
  const renewed = { ...keptAccount, tokens, last_refresh };
  replaceFile(kept, JSON.stringify(renewed));
}

function replaceFile(path, text) {
  const unfinished = `${path}.unfinished`;
  files.rmSync(unfinished, { force: true });
  const opened = files.openSync(unfinished, "wx", OWNER_ONLY);
  try {
    files.writeFileSync(opened, text);
    files.fsyncSync(opened);
  } finally {
    files.closeSync(opened);
  }
  files.renameSync(unfinished, path);
}

const [action, fileName] = process.argv.slice(-2);
try {
  actions[action](`${LOGIN_FOLDER}/${fileName}`);
} catch (problem) {
  console.error(problem.message);
  process.exitCode = 1;
}
