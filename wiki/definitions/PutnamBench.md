---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 1692 hand-built formalizations of 640 theorems from the Putnam Mathematical Competition, in Lean 4 and Isabelle and 412 of them also in Coq, scored by pass@n in each proof assistant."
source: "[[tsoukalas2024putnambench]]"
locator: "Abstract; Section 3 and Table 1"
measures: "A prover's ability to solve Putnam competition problems, a broad range of undergraduate mathematics, by writing machine-checkable proofs in Lean 4, Isabelle or Coq."
domain: mathematics
metric: "pass@n: whether the prover produces a successful proof, as determined by the formal proof environment, given a budget of n proof attempts."
items: 1692
review: draft
---

**PutnamBench** is a multi-language benchmark of hand-constructed formalizations of 640 theorems sourced from the William Lowell Putnam Mathematical Competition: 640 in Lean 4 and Isabelle, and 412 in Coq, 1692 formalizations in aggregate, with the informal problem statements included where applicable ([[tsoukalas2024putnambench]], Abstract and Section 3). For roughly 60% of the problems, which ask for a closed-form solution together with a proof of correctness, the solution is factored out of the theorem statement, so that a prover can either exhibit its own solution and prove its correctness or take the given one and prove it, and the benchmark ships no proofs ([[tsoukalas2024putnambench]], Section 3, "Factored Solutions" and "Dataset Contamination"). Evaluation is per language with the pass@n metric — whether a successful proof is produced within a budget of $n$ proof attempts, as determined by the formal proof environment — and in the paper's evaluation the neural and symbolic methods tested together solve at most six of the problems ([[tsoukalas2024putnambench]], Section 4 and Table 3).

```quote
We present PutnamBench, a new multi-language benchmark for evaluating the ability of neural theorem-provers to solve competition mathematics problems. PutnamBench consists of 1692 hand-constructed formalizations of 640 theorems sourced from the William Lowell Putnam Mathematical Competition, the premier undergraduate-level mathematics competition in North America. [...] PutnamBench requires significant problem-solving ability and proficiency in a broad range of topics taught in undergraduate mathematics courses.
```

## Remarks

- The problems cover algebra, analysis, number theory, geometry, linear algebra, abstract algebra, combinatorics, probability and set theory; the formalizations follow the variety of the competition's problems, with few geometry and probability problems because of limited library support for those topics ([[tsoukalas2024putnambench]], Table 2).
- The formalizations draw on each proof assistant's mathematical libraries: Mathlib for Lean 4, the HOL standard library for Isabelle, and MathComp, MathComp-Analysis, Stdlib, Stdpp, Coquelicot, GeoCoq and Coqtail for Coq; formalizations in one language do not always transfer to another ([[tsoukalas2024putnambench]], Section 3).
- The Lean 4 and Isabelle formalizations are released under the Apache 2.0 licence and the Coq ones under the MIT licence, aligned with the licences of the repositories each language uses; the informal statements are included with permission from the Mathematical Association of America ([[tsoukalas2024putnambench]], Section 3).
- The paper evaluates GPT-4o, COPRA, ReProver, DSP, Sledgehammer, Tactician and CoqHammer, and reports that these approaches solve at most a handful of the problems, establishing the benchmark as a hard open challenge for neural theorem-proving ([[tsoukalas2024putnambench]], Abstract and Section 4).
