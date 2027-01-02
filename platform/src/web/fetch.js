// One request with the browser's fetch. Used by http.rs.

/**
 * Answers [status, [[name, value]], bytes]; throws when no answer came, the time ran out or
 * the body is over `maxBody` bytes.
 */
export async function fetch_request(method, url, headers, body, timeoutMs, maxBody) {
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), timeoutMs);
  try {
    const response = await fetch(url, {
      method,
      headers,
      body,
      signal: abort.signal,
      credentials: "omit",
      redirect: "error",
      cache: "no-store",
      referrerPolicy: "no-referrer",
    });
    const chunks = [];
    let length = 0;
    const reader = response.body?.getReader();
    while (reader) {
      const { done, value } = await reader.read();
      if (done) break;
      length += value.length;
      if (length > maxBody) {
        abort.abort();
        throw new Error("the answer is too large");
      }
      chunks.push(value);
    }
    const data = new Uint8Array(length);
    let at = 0;
    for (const chunk of chunks) {
      data.set(chunk, at);
      at += chunk.length;
    }
    return [response.status, [...response.headers], data];
  } finally {
    clearTimeout(timer);
  }
}
