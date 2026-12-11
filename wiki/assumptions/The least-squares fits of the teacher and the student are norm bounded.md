---
type: assumption
summary: The teacher and the student are the norm-constrained least-squares fits to the target and to the teacher, with the student's norm bound no larger than the teacher's and both below the target's own norm.
axis: objective
source: "[[busbridge2025distillationlaws]]"
locator: "Appendix C.1.1, Equations (14)-(15) and the paragraph after them"
review: draft
---

The teacher and the student are the least-squares fits to the target and to the teacher in their own hypothesis spaces, and each fit's norm is bounded by a constant. Write $g^\star$ for the teacher's fit to the target $f^\star$ and $h^\star$ for the student's fit to the teacher. The source bounds the norm of $g^\star$ by a constant it writes `T` and the norm of $h^\star$ by a smaller constant it writes `D`, and both by the norm `M` of the target itself, so that `D ≤ T < M`: the student's bound is the smaller of the two and neither bound reaches the target's norm.

```quote
$\displaystyle g^{\star}$
$\displaystyle=\min_{g\in\mathcal{H}_{t}^{m}}\|g-f^{\star}\|_{\mathcal{H}}\ \text{s.t}\ \|g\|_{\mathcal{H}}\leq T,$

$\displaystyle h^{\star}$
$\displaystyle=\min_{h\in\mathcal{H}_{s}^{n}}\|h-g^{\star}\|_{\mathcal{H}}\ \text{s.t}\ \|h\|_{\mathcal{H}}\leq D,$

where $g^{\star},h^{\star}$ are the optimal teacher and student respectively, and $D\leq T<M$.
```

> [!notation]
> - $g^\star$ — the teacher's least-squares fit to the target $f^\star$, whose norm the source bounds by the constant it writes `T`; the source writes it `g*`.
> - $h^\star$ — the student's least-squares fit to the teacher $g^\star$, whose norm the source bounds by the smaller constant it writes `D`; the source writes it `h*`.

## Remarks

- The source states the two constraints inside the setup of the kernel-regression proof of the capacity gap, as constrained optimisations (Equations 14 and 15) with the ordering `D ≤ T < M` in the paragraph after them, and not as a numbered assumption.
- The ordering is what makes the capacity gap bite: with the student's bound `D` no larger than the teacher's `T` and both below the target's norm `M`, a teacher that grows past the student's capacity spreads its fit over basis functions the student cannot reach, which scales the student's fit down and raises its error. This is the case $m \ge n$ of the proof, and it holds only under these bounds.
- The three bound constants keep the source's letters `T`, `D` and `M` in code, as [[A stronger teacher raises the student's error once its capacity exceeds the student's]] does, because the wiki gives `T` to the temperature of the softmax (on [[Knowledge distillation (definition)]]) and `D` and `M` to other quantities; this note gives them no letters of its own.