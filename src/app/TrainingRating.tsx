import { ChartLineUp } from "@phosphor-icons/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { OjAccount } from "../ipc/oj-practice";
import { loadCodeforcesRatingHistory, type RatingPoint } from "../ipc/training-overview";
import { ExternalSourceLink } from "./ExternalSourceLink";

const contestDate = new Intl.DateTimeFormat("zh-CN", { year: "numeric", month: "short", day: "numeric" });
const shortDate = new Intl.DateTimeFormat("zh-CN", { month: "short", day: "numeric" });

export function TrainingRating({ account, accountsReady }: { account: OjAccount | undefined; accountsReady: boolean }) {
  const [history, setHistory] = useState<RatingPoint[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!account) return;
    let active = true;
    loadCodeforcesRatingHistory().then((data) => { if (active) setHistory(data); })
      .catch(() => { if (active) setFailed(true); });
    return () => { active = false; };
  }, [account, attempt]);

  const latest = history?.[history.length - 1];
  const peak = history?.reduce<number | null>((max, point) => max === null ? point.rating : Math.max(max, point.rating), null);

  return <section className="training-card training-rating" aria-labelledby="training-rating-title">
    <header className="training-card-heading">
      <h2 id="training-rating-title"><ChartLineUp aria-hidden="true" size={19} />Codeforces Rating</h2>
      {account && <span className="training-mono">{account.handle}</span>}
    </header>
    <dl className="training-rating-stats">
      <div><dt>当前 Rating</dt><dd>{latest?.rating ?? account?.rating ?? "—"}</dd></div>
      <div><dt>历史最高</dt><dd>{peak ?? "—"}</dd></div>
      <div><dt>计分比赛</dt><dd>{history?.length ?? "—"}<small>场</small></dd></div>
    </dl>
    {history?.length ? <RatingHistory history={history} />
      : <div className="training-rating-empty">
        <ChartLineUp aria-hidden="true" size={26} weight="light" />
        {failed ? <><p role="status">暂时无法读取 Rating 历史。</p><button type="button" className="secondary-action" onClick={() => {
          setFailed(false); setAttempt((value) => value + 1);
        }}>重试</button></>
          : <p role="status">{history ? "这个账号还没有计分比赛记录。"
            : account ? "正在读取比赛成绩…"
              : accountsReady ? "同步 Codeforces 账号后即可查看 Rating 曲线。" : "等待读取账号…"}</p>}
      </div>}
  </section>;
}

function RatingHistory({ history }: { history: RatingPoint[] }) {
  const [recent, setRecent] = useState(false);
  const [selected, setSelected] = useState<number | null>(null);
  const points = recent ? history.slice(-12) : history;
  const index = selected ?? points.length - 1;
  const point = points[index];
  const change = point.rating - point.oldRating;
  const sign = change > 0 ? "+" : "";

  return <div className="training-history">
    {history.length > 12 && <div className="training-range" role="group" aria-label="Rating 范围">
      <button type="button" aria-pressed={!recent} onClick={() => { setRecent(false); setSelected(null); }}>全部</button>
      <button type="button" aria-pressed={recent} onClick={() => { setRecent(true); setSelected(null); }}>最近12场</button>
    </div>}
    <RatingPlot points={points} index={index} />
    {points.length > 1 && <label className="training-scrubber">查看场次
      <input type="range" min={0} max={points.length - 1} value={index}
        aria-valuetext={`${point.contestName}，Rating ${point.rating}`}
        onInput={(event) => setSelected(event.currentTarget.valueAsNumber)} />
    </label>}
    <div className="training-contest">
      <time dateTime={new Date(point.time * 1000).toISOString()}>{contestDate.format(point.time * 1000)}</time>
      <ExternalSourceLink url={`https://codeforces.com/contest/${point.contestId}`}>{point.contestName}</ExternalSourceLink>
      <b className="training-contest-score">{point.rating} <small className={change < 0 ? "training-loss" : "training-gain"}>{sign}{change}</small></b>
    </div>
  </div>;
}

function RatingPlot({ points, index }: { points: RatingPoint[]; index: number }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const draw = () => {
      const { width, height } = canvas.getBoundingClientRect();
      if (width < 100 || height < 60) return;
      const context = canvas.getContext("2d");
      if (!context) return;
      const scale = window.devicePixelRatio || 1;
      canvas.width = Math.round(width * scale);
      canvas.height = Math.round(height * scale);
      context.setTransform(scale, 0, 0, scale, 0, 0);
      drawRatingPlot(context, width, height, points, index);
    };
    draw();
    const observer = typeof window.ResizeObserver === "function" ? new window.ResizeObserver(draw) : null;
    observer?.observe(canvas);
    return () => observer?.disconnect();
  }, [points, index]);

  return <canvas className="training-plot" ref={canvasRef} role="img"
    aria-label={`Codeforces Rating 曲线，显示 ${points.length} 场比赛`} />;
}

function drawRatingPlot(context: CanvasRenderingContext2D, width: number, height: number, points: RatingPoint[], index: number) {
  const left = 42, right = width - 10, top = 12, bottom = height - 30;
  const start = points[0].time, end = points[points.length - 1].time;
  const extremes = points.reduce((limits, point) => ({
    min: Math.min(limits.min, point.rating), max: Math.max(limits.max, point.rating),
  }), { min: points[0].rating, max: points[0].rating });
  const step = Math.max(50, Math.ceil((extremes.max - extremes.min) / 150) * 50);
  const low = Math.floor((extremes.min - step * .25) / step) * step;
  const high = Math.ceil((extremes.max + step * .25) / step) * step;
  const positionX = (time: number) => start === end ? (left + right) / 2 : left + (right - left) * (time - start) / (end - start);
  const positionY = (rating: number) => bottom - (bottom - top) * (rating - low) / (high - low);
  context.font = "11px 'Segoe UI', sans-serif";
  context.fillStyle = "#795866";
  context.strokeStyle = "#ecdce3";
  context.textAlign = "right";
  for (let value = low; value <= high; value += step) {
    const y = positionY(value);
    context.beginPath(); context.moveTo(left, y); context.lineTo(right, y); context.stroke();
    context.fillText(String(value), left - 7, y + 4);
  }

  const coordinates = points.map((point) => [positionX(point.time), positionY(point.rating)] as const);
  const drawLine = () => {
    context.beginPath();
    context.moveTo(...coordinates[0]);
    for (const coordinate of coordinates.slice(1)) context.lineTo(...coordinate);
  };
  if (coordinates.length > 1) {
    const wash = context.createLinearGradient(0, top, 0, bottom);
    wash.addColorStop(0, "#f4bad1");
    wash.addColorStop(1, "#fff3f8");
    drawLine();
    context.lineTo(coordinates[coordinates.length - 1][0], bottom); context.lineTo(coordinates[0][0], bottom); context.closePath();
    context.fillStyle = wash; context.fill();
    drawLine();
    context.strokeStyle = "#a83261"; context.lineWidth = 2; context.lineJoin = "round"; context.stroke();
  }

  const [x, y] = coordinates[index];
  context.strokeStyle = "#b77591"; context.lineWidth = 1;
  context.setLineDash([3, 3]);
  context.beginPath(); context.moveTo(x, y); context.lineTo(x, bottom); context.stroke();
  context.setLineDash([]);
  context.beginPath(); context.arc(x, y, 4, 0, Math.PI * 2);
  context.fillStyle = "#a83261"; context.fill();
  context.strokeStyle = "#fffafb"; context.lineWidth = 2; context.stroke();
  context.fillStyle = "#795866";
  context.textAlign = start === end ? "center" : "left";
  const yearsDiffer = new Date(start * 1000).getFullYear() !== new Date(end * 1000).getFullYear();
  const dateFormat = yearsDiffer ? contestDate : shortDate;
  context.fillText(dateFormat.format(start * 1000), positionX(start), bottom + 18);
  if (end !== start && dateFormat.format(end * 1000) !== dateFormat.format(start * 1000)) {
    context.textAlign = "right";
    context.fillText(dateFormat.format(end * 1000), right, bottom + 18);
  }
}
