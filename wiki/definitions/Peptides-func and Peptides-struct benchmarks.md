---
type: definition
kind: object
summary: "Two long-range graph tasks on 15,535 peptide graphs: function classification (Peptides-func) and structure regression (Peptides-struct)."
axis: [data, target]
source: "[[barbero2024locality]]"
locator: "Section 6 and Appendix B.1"
review: draft
---

The **Peptides-func and Peptides-struct benchmarks** are the two tasks on the $15{,}535$ peptide graphs of the Long Range Graph Benchmark: Peptides-func is a graph-classification task whose target is the peptide function among $10$ classes, scored by average precision, and Peptides-struct is a graph-regression task whose target is the three-dimensional properties of the peptides, scored by mean absolute error.

```quote
We consider the Peptides ($15\,535$ graphs) and PCQM-Contact ($529\,434$ graphs) datatsets, from the Long Range Graph Benchmark (LRGB). [...] There are two tasks associated with Peptides, a peptide function classification task Peptides-func and a peptide structure regression task Peptides-struct.
```

## Remarks

The source reports the $10$ classes and the average precision of Peptides-func and the three-dimensional properties and mean absolute error of Peptides-struct in Appendix B.1, and uses a $70\%/15\%/15\%$ train/validation/test split for both tasks.
