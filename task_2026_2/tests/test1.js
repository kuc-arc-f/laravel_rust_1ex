// ローカルタイム（JST環境なら日本時間）で指定
const msLocal = new Date(2026, 11, 17, 15, 30, 0).getTime(); // 月は0始まり（11 = 12月）

// ISO文字列で指定（タイムゾーンを明示するのが安全）
const msJst = new Date("2026-12-17T00:00:00+09:00").getTime();
console.log("msJst=", msJst)
const msUtc = Date.parse("2026-12-17T06:30:00Z");

// Number() でも同じ数値になる
const msNum = Number(new Date("2026-12-17T15:30:00+09:00"));
