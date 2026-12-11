---
type: paper
title: "Axiomatic Attribution for Deep Networks"
authors: [Mukund Sundararajan, Ankur Taly, Qiqi Yan]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning, PMLR 70:3319-3328"
arxiv: "1703.01365"
doi: 10.48550/arXiv.1703.01365
summary: States sensitivity and implementation invariance as axioms for attribution methods, shows that gradients, deconvolution, guided backpropagation, DeepLift and LRP each break one, and defines integrated gradients.
review: draft
---

## What it shows

- An attribution of a prediction at an input, relative to a baseline, is a vector with one entry per input feature, the contribution of that feature to the prediction (Definition 1).
- Gradients violate sensitivity: for the one-variable network $f(x)=1-\max(1-x,0)$, the input $x=2$ against the baseline $x=0$ changes the output from $0$ to $1$, and the gradient at the input is zero.
- Deconvolution and guided backpropagation violate sensitivity, and DeepLift and layer-wise relevance propagation violate implementation invariance; the paper gives two functionally equivalent networks for which DeepLift and LRP attribute differently (Appendix B, Figure 7).
- Integrated gradients, the path integral of the gradient along the straight line from the baseline to the input, satisfy completeness: the attributions add up to the difference between the output at the input and at the baseline (Proposition 1). Completeness implies sensitivity (Remark 2).
- Path methods are the only methods that satisfy implementation invariance, the dummy part of sensitivity, linearity and completeness (Proposition 2, after Friedman 2004), and integrated gradients is the unique path method that is symmetry-preserving (Theorem 1).
- The method is applied to an object recognition network, a diabetic retinopathy model, a question classifier, a translation model and a chemistry model, and the attributions are read as debugging and rule-extraction aids.

## Limits

- The axioms are conditions the authors say every attribution method must satisfy; they also say that integrated gradients is not the unique method satisfying sensitivity and implementation invariance, and that other path methods satisfy implementation invariance, completeness and sensitivity (Remark 3).
- Completeness is proved for functions differentiable almost everywhere with integrable partial derivatives; in practice the integral is approximated by a sum of 20 to 300 gradient evaluations, and the paper recommends checking that the approximation adds up.
- The baseline is not determined by the method. The paper says how to choose one for each application, and its examples compare attributions visually.
- The applications are qualitative: no experiment measures whether the attributions are more accurate than those of another method.
