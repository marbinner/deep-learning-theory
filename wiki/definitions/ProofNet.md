---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 371 undergraduate-level mathematics problems, each a Lean 3 formal theorem statement with its natural language statement and proof, for autoformalization and formal proving."
source: "[[azerbayev2023proofnet]]"
locator: "Abstract and Section 2"
measures: "The ability of a language model to translate undergraduate-level mathematics between natural language and Lean 3 (statement autoformalization and informalization) and to produce formal proofs of undergraduate-level statements (formal theorem proving)."
domain: [reasoning, mathematics]
metric: "For statement autoformalization, the accuracy of the formal statement judged by a human expert, with the typecheck rate (the proportion of samples that are well-formed Lean statements, not counting statements copied from the prompt) as an automatic predictor; for informalization, the compile rate of the generated LaTeX and the accuracy judged by a human expert; BLEU is reported as a secondary metric."
items: 371
review: draft
---

**ProofNet** is a benchmark of 371 examples of undergraduate-level mathematics, each consisting of a formal theorem statement in the Lean 3 theorem prover with its natural language theorem statement and a natural language proof ([[azerbayev2023proofnet]], Abstract, Section 2). The problems are drawn primarily from exercises in popular undergraduate pure mathematics textbooks — in analysis (Rudin, Pugh, Stein and Shakarchi), linear algebra (Axler), abstract algebra (Dummit and Foote, Herstein, Artin), topology (Munkres) and the Putnam Competition — and cover real and complex analysis, linear algebra, abstract algebra and topology (Abstract, Appendix B). Problems were selected to be self-contained, to formalize naturally, to avoid the abstract theory-building style of mathlib so as to lower the risk of train-test overlap, and to give broad coverage of the undergraduate curriculum and a range of difficulties (Section 2). The parallel data supports four tasks: formal theorem proving (given a formal statement, produce a formal proof), informal theorem proving (given an informal statement, produce an informal proof), autoformalization and informalization of statements, and autoformalization of proofs (given an informal statement, its informal proof and its formal statement, produce a formal proof) (Section 2, "Supported Tasks"); of these, the paper evaluates autoformalization and informalization of statements (Section 4). In the paper's baselines, the correctness of an autoformalization is judged by a human expert, because there is no general way to verify automatically that two Lean statements that are not definitionally equal have the same mathematical content (Section 4.1.1).

```quote
We introduce ProofNet, a benchmark for autoformalization and formal proving of undergraduate-level mathematics. The ProofNet benchmarks consists of 371 examples, each consisting of a formal theorem statement in Lean 3, a natural language theorem statement, and a natural language proof. The problems are primarily drawn from popular undergraduate pure mathematics textbooks and cover topics such as real and complex analysis, linear algebra, abstract algebra, and topology.
```

## Remarks

- The full dataset is available at <https://huggingface.co/datasets/hoskinson-center/proofnet> under the MIT license, and the code to replicate the experiments at <https://github.com/zhangir-azerbayev/ProofNet> (footnote 1); the dataset card and repository carry the same MIT license.
- The dataset fields are an identifier, the natural language statement, the natural language proof in LaTeX, the formal statement in Lean 3, and a file header with the imports and namespaces the formal statement needs (the dataset card).
- The paper evaluates statement autoformalization and informalization with in-context learning, prompt retrieval and distilled backtranslation, using the proofGPT models it trains and open-sources (1.3 and 6.7 billion parameters, initialized with weights from a development version of the Pythia suite rather than the open-sourced Pythia weights, and fine-tuned on the proof-pile) together with Code-davinci-002 (Sections 3–5, Table 3). It leaves formal theorem proving and proof autoformalization to future work (Section 4).
- Not all kinds of mathematical problems can be naturally formalized: word problems are excluded, as are exercises that require computing an unknown quantity and problems that depend on parts of Lean's mathlib that were relatively less mature, such as Euclidean geometry or combinatorics (Section 2).
- The Lean 3 statements have Lean 4 ports in other repositories; the dataset repository itself warns that Lean 3 is no longer maintained and points to such a port (the repository README).
