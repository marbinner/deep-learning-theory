---
type: result
summary: A single linear self-attention layer trained on linear regression tasks reproduces one gradient descent step, and deeper trained models align with a variant the authors hypothesize to apply an iterative curvature correction.
rigor: empirical
provenance: published
source: "[[vonoswald2023transformers]]"
locator: "Section 3, Figures 2 and 3"
uses: ["[[A linear self-attention layer implements one step of gradient descent]]"]
models: ["[[Linear regression]]", "[[Linear attention model]]"]
review: draft
---

A single linear self-attention layer is trained on linear regression tasks with $n = 10$ in-context examples, inputs uniform on $[-1,1]^{10}$ and teacher weight matrices drawn from $\mathcal{N}(0, I)$, with the loss on the last token only. After training, the layer's predictions, its sensitivities to the query input and its losses on held-out tasks agree with one gradient step whose learning rate is tuned. A scalar correction makes the trained weights interpolate with the constructed weights without increasing the loss.

Trained two-layer recurrent and five-layer non-recurrent self-attention models outperform plain gradient descent. They align instead with a variant that transforms each input by subtracting a multiple of $X X^\top x$ before the step; the authors call it GD++ and, on the evidence of the condition numbers of the transformed Hessian, hypothesize the transformation to be an iterative curvature correction. The learning rate and the strength of the transformation are tuned for each model.

## Method

Empirical. [[vonoswald2023transformers]] compare the trained layer with the construction of [[A linear self-attention layer implements one step of gradient descent]] using the distance between predictions and between sensitivities, and by interpolating between the trained and constructed weights. Details of the tasks and training are in Appendix A.12; the construction of the GD++ update and the condition-number evidence for the curvature hypothesis are in Appendix A.10.

## Remarks

- The agreement is not exact: the initial weight matrix of the inner linear model is not directly observable, so the comparison is up to a scalar correction.
- The experiments use linear self-attention. The paper reports that softmax attention and layer normalization match gradient descent less well in the same tasks (Appendix A.9).
- For the deeper models the paper reports that the same scalar correction is not enough to interpolate without a loss increase (Section 3).
