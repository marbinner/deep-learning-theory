---
type: result
summary: A model provably generalizes compositionally if and only if its graph is structurally aligned and its training-data component representations are unambiguous and minimized, given seen test component inputs.
rigor: proved
kind: theorem
provenance: published
source: "[[li2025theoretical]]"
locator: "Theorem 1"
assumes: ["[[Every test component input is seen in training]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
shows: ["[[Compositional generalization (definition)]]"]
uses: []
models: []
architectures: []
about: ["[[Compositional generalization]]"]
review: draft
---

In the graph framework of [[li2025theoretical]], a model provably enables compositional generalization — correctness on all training samples implies correctness on all test samples — if and only if it has an Aligned Structure–Unambiguous Minimized Representation (AS-UMR). AS-UMR requires that the model's hypothesis graph set aligns structurally with some reference graph set of the task (the same number of nodes, aligned components and identical input index tuples at each topological position), and that, at every component, the mapping between hypothesis and reference values on training data is well-defined (unambiguous) and has domain size equal to its image size (minimized). The necessity direction uses the assumption that every test component input is seen in training and that the model predicts every training sample correctly; the sufficiency direction requires neither. The proof is formalized in Lean 4.

```quote
A model provably enables compositional generalization (Definition 5) if and only if it has Aligned Structure-Unambiguous Minimized Representation (AS-UMR, Definition 10).
```

## Proof

Proved in [[li2025theoretical]] (Section 3 and Appendix B) and machine-verified in Lean 4. The source also works through a three-input XOR task trained on six of eight combinations and verifies the condition on the SCAN jump split (Section 5, Appendix F).

## Remarks

- The qualifier "provably" comes from the seen-test-component-inputs assumption: the source argues that without additional constraints training cannot distinguish compositional from non-compositional solutions unless every test component input was observed in training.
- The source emphasizes that AS-UMR splits into three design levers: structural alignment for architecture, unambiguous representation for training-data diversity, and minimized representation for regularization. The condition is about graphs and correctness on samples; it does not analyze optimization.
