---
type: result
summary: "In a kernel-regression model with norm-constrained function spaces trained on infinite data, the student's error falls as the teacher's capacity grows below the student's and rises once it exceeds the student's."
rigor: proved
kind: theorem
provenance: published
source: "[[busbridge2025distillationlaws]]"
locator: "Appendix C.1, Lemma C.1, Lemma C.2 and the U-shape conclusion"
about: ["[[Distillation scaling laws]]"]
assumes: ["[[The least-squares fits of the teacher and the student are norm bounded]]", "[[The teacher and the student are trained on infinitely many samples]]"]
review: draft
---

This is a theorem about the paper's kernel-regression setting and nothing about trained networks: the paper proves the U-shape there and believes the principle carries over, without proving it for neural networks. Let the target $f^\star$ lie in a Hilbert space $\mathfrak{H}$ with orthonormal basis $\{\varphi_i\}$ and coefficients whose norm is finite, and let the teacher and the student be the norm-constrained least-squares fits to the target and to the teacher, respectively, in the finite-dimensional subspaces $\mathfrak{H}_{\mathrm{t}}^m$ and $\mathfrak{H}_{\mathrm{s}}^n$ spanned by the first $m$ and $n$ basis functions, the norm of the student's fit bounded by a constant no larger than that of the teacher's, and both below the norm of the target. Both are trained on infinitely many samples, so the analysis is entirely in function space. Write $e_{\mathrm{stu}}$ for the error of the optimal student to the target. Then, as a function of the teacher's capacity $m$:

- for $1 \le m < n$, the student's error is monotonically non-increasing in $m$;
- for $m \ge n$, it is monotonically non-decreasing in $m$,

so the error is U-shaped in $m$ with its rise beginning where the teacher's capacity passes the student's.

```quote
Conclusion (U-shaped trend). Combining these two cases: [...] Therefore, as a function of $m$, the student error $e_{\text{student}}(m,n,T,D)$ first decreases and then increases (for $m\geq n$) (for $m\leq n$), giving a u-shape in student error due to a capacity gap between the teacher and the student.
```

> [!notation]
> - $\mathfrak{H}$ — the Hilbert space the target lives in and in which both fits are measured. The source writes it `\mathcal{H}`, which this wiki reserves for a reproducing kernel Hilbert space, so this note renames it.
> - $e_{\mathrm{stu}}$ — the error of the optimal student to the target in the norm of $\mathfrak{H}$, as a function of the teacher's capacity $m$, the student's capacity $n$ and the two norm constraints. The source writes it `e_student`; this note renames it, since the wiki gives `e` to the estimation error.
> - $\mathfrak{H}_{\mathrm{t}}^m$, $\mathfrak{H}_{\mathrm{s}}^n$ — the function spaces of the teacher and of the student: the spans of the first $m$ and the first $n$ basis functions. The source bounds the norms of the two fits by constants it writes `D` and `T`, with the student's bound the smaller; this note does not give those constants letters of its own, since the wiki gives both to other quantities.

## Proof

In the source, Appendix C.1: Lemma C.1 solves for the optimal teacher, Lemma C.2 for the optimal student, and the two cases of the U-shape are proved from the norm constraints. The mechanism: below the student's capacity a larger teacher lets the student fit more of the target within its own norm constraint; above it, the teacher spreads its capacity over basis functions the student cannot reach, which scales the student's fit down and raises its error.

## Remarks

- The source's Hilbert space, written $\mathfrak{H}$ here, is the space the target and both fits live in, with its inner product norm $\lVert \cdot \rVert$; the source writes it `\\mathcal{H}`, a letter the wiki reserves for a reproducing kernel Hilbert space.

- The teacher's error decreases monotonically in $m$ throughout (Lemma C.1); only the student's error turns around.
- The setting assumes infinite training data and works in function space; it is a demonstration that a capacity gap provably degrades the student, which the paper offers as an explanation of the U-shape its language-model runs show, and says the principle is expected to carry over to neural networks, without proving it there.
- The source writes the target as `f*` and identifies it with `f^\star` of the wiki; the coefficients of the target are the wiki's without a name in the source.
