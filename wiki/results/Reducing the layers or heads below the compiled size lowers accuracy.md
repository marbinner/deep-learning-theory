---
type: result
summary: On most of the synthetic sequence tasks, reducing the number of layers or heads below the size a RASP program compiles to lowers test accuracy, and some reduced transformers fail completely.
rigor: empirical
provenance: published
source: "[[weiss2021thinking]]"
locator: "Section 5, Table 2"
assumes: ["[[Algorithmic reasoning tasks]]", "[[Cross-entropy loss]]", "[[Adam]]"]
uses: ["[[Compilation of a RASP program to a transformer]]", "[[RASP (definition)]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[RASP]]"]
review: draft
---

Take the number of layers $L$ and heads $h$ that a [[RASP (definition)|RASP]] program compiles to for a task, and train transformers that are smaller than that: $(L-1, h)$, $(L, h-1)$, or $(L-1, 2h)$ where the control is possible. On most of the tasks, the average test accuracy falls below that of the transformer at $(L, h)$, and several of the reduced transformers fail completely to learn the task (Table 2 of [[weiss2021thinking]]). For reverse the average falls from 99.9% at $(2,1)$ to 23.1% at $(1,1)$; for double histogram from 99.0% at $(2,2)$ to 40.5% at $(1,2)$; for most-frequent tokens from 93.9% at $(3,2)$ to 84.0% at $(2,2)$. Sort is the exception: removing one layer leaves it at 99.0% against 99.8% at the compiled size, and the one-layer-fewer, twice-as-many-heads control reaches 99.9%.

```quote
For most of the tasks, the results show a clear drop in accuracy as the number of heads or layers is reduced below that obtained by our compiled RASP solutions for the same tasks—several of these reduced transformers fail completely to learn their target languages. The main exception to this is sort, which appears unaffected by the removal of one layer, and even achieves its best results in this case.
```

## Method

For each task, the paper trains transformers at up to four sizes relative to the compiled $(L, h)$: the compiled size itself, one layer fewer, one head fewer, and one layer fewer with twice as many heads. The last is a control for whether a loss comes from the missing layer or from the smaller total number of heads, and its embedding dimension is doubled so that each head keeps its width. The models are otherwise those of the first experiment: trained for 100 epochs with Adam, embedding dimension 256 and feed-forward dimension 512, on sequences of length 0 to 100 (Section 5, Appendix A.2). Histogram with a beginning-of-sequence token is left out because it compiles to a single layer with a single head, so no smaller size exists; Dyck-2 again uses the added `select_best` operation.

## Remarks

- The table reports average test accuracy, while the first experiment reports the best of four, so the two are not directly comparable at the compiled size.
- The fall is not monotone on every task. For sort, removing a layer leaves 99.0% against 99.8% at the compiled size, and the control with one layer fewer and twice as many heads reaches 99.9%; the paper says the trained single-layer model appears to implement bucket sort, which a single full-attention head can do because the alphabet is bounded. For most-frequent tokens the drop from removing a head is small, from 93.9% to 92.1%.
- The paper reads the drops as evidence that its compiled sizes are not merely sufficient but close to necessary for these tasks. A drop in accuracy is not a proof that no smaller transformer computes the task, and the paper does not claim one.
- The source does not report the initialization, so it is listed as unreported; the loss is the standard cross-entropy loss on the target output, which the paper names in the caption of Figure 1 and in Appendix A.2.
