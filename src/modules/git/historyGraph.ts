import type { GitHistoryCommit } from '../../shared/contracts/poc'

const maxLanes = 12
const laneGap = 10
export const graphWidth = maxLanes * laneGap + laneGap

type Segment = { from: number; to: number; start: number; end: number }

export function layoutHistory(
  commits: readonly GitHistoryCommit[],
  previousLanes: readonly (string | null)[],
) {
  const lanes = [...previousLanes]
  const pageOids = new Set(commits.map((commit) => commit.oid))

  function reserve(oid: string) {
    const existing = lanes.indexOf(oid)
    if (existing >= 0) return existing
    const available = lanes.indexOf(null)
    if (available >= 0) {
      lanes[available] = oid
      return available
    }
    if (lanes.length === maxLanes) return maxLanes
    return lanes.push(oid) - 1
  }

  const rows = commits.map((commit) => {
    const incoming = lanes.indexOf(commit.oid)
    const current = incoming >= 0 ? incoming : reserve(commit.oid)
    const x = (lane: number) => lane * laneGap + laneGap / 2
    const point = x(current)
    const segments: Segment[] = []
    // Keep unconsumed parent lanes continuous across every intervening row.
    lanes.forEach((oid, lane) => {
      if (oid !== null && lane !== current)
        segments.push({ from: x(lane), to: x(lane), start: 0, end: 24 })
    })
    if (current < maxLanes) {
      if (incoming >= 0)
        segments.push({ from: point, to: point, start: 0, end: 12 })
      lanes[current] = null
    }

    let omittedConnections = current === maxLanes
    if (!commit.shallowBoundary) {
      for (const parent of commit.parents) {
        const target = reserve(parent)
        if (target === maxLanes) {
          omittedConnections = true
        } else {
          segments.push({ from: point, to: x(target), start: 12, end: 24 })
        }
      }
    }
    return {
      commit,
      segments,
      point,
      omittedConnections,
      continues:
        !commit.shallowBoundary &&
        commit.parents.some((oid) => !pageOids.has(oid)),
    }
  })
  return { rows, lanes }
}
