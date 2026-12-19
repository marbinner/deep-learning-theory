---
type: result
summary: "In low-rank matrix completion with a deep linear network, sufficiently long pre-training on a higher-rank task impairs generalization to a lower-rank task, more strongly for deeper networks and in the low-sample regime."
rigor: empirical
provenance: published
source: "[[kleinman2024critical]]"
locator: "Section 4.2 and Figures 4 and 5"
assumes: ["[[Low-rank matrix completion task]]", "[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Small initialization of the weights]]"]
shows: ["[[Critical learning periods]]"]
uses: []
models: ["[[Matrix factorization]]"]
architectures: []
about: ["[[Implicit bias after pretraining]]"]
review: draft
---

Consider a [[Low-rank matrix completion task|low-rank matrix completion task]] fitted by a [[Deep linear network (definition)|deep linear network]] of depth $L$ with the [[Squared loss|squared loss]], [[Small initialization of the weights|small initialization]] and [[Gradient descent (definition)|gradient descent]] with a constant learning rate. When a network is pre-trained for a sufficiently long time on a matrix completion task whose ground-truth matrix has rank $10$ and then trained on a task whose ground-truth matrix has rank $5$, the pre-training impairs the reconstruction error of the fitted matrix on the final task (measured as the average squared error per entry of the whole matrix): the impairment grows with the depth $L$ of the factorization (a depth-one parameterization is unaffected), it is most prevalent in the low-sample regime and is not observed when the number of observed entries is large ($3000$ or $4000$), and pre-training on a lower-rank task does not impair a higher-rank final task (Section 4.2 and Figures 4 and 5 of [[kleinman2024critical]]).

```quote
We also find that deeper networks are more affected by the deficit of pre-training on a different higher rank initial task (Fig. 4, right). We do not observe any sensitivity in depth $D=1$ parametrization, as only components corresponding to observed entries get updated during both the pre-training and final task, and hence generalization to the unobserved entries will not be affected (being equivalently poor). [...] We find critical learning periods when going from a higher rank task to a lower rank final task (Fig. 4, right), but not when going from a lower to higher rank tasks.
```

## Method

The source uses ground-truth matrices of size $100 \times 100$ and matrices of the same size for all $L$ factors of the deep linear network, with $L$ varied from $1$ to $3$ in Figure 4 and fixed at $L = 3$ when the rank of the pre-training task is varied (Sections 4.1 and 4.2). Unless stated otherwise, it observes $2000$ entries, uses the same observations for pre-training and the final task, and initializes each factor with independent entries of standard deviation $0.01^{1/L}/10$, the source's form with initial scale $0.01$ and matrix side $100$; it trains by batch gradient descent with a constant learning rate of $0.2$, then trains on the final task for $30000$ additional epochs (Section 4.1 and Appendix A.2 of the source). Reconstruction error is the average squared error per entry of the whole product matrix (Appendix A.2). The source also varies the scale of the initialization and the random seed and reports the same effect (Appendix A.2.1, Figure 8).

## Remarks

- On [[Implicit bias after pretraining]]: In the setting of this observation — a [[Deep linear network (definition)|deep linear network]] with [[Small initialization of the weights|small initialization]] pre-trained by [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]] on a rank-$10$ [[Low-rank matrix completion task|matrix completion task]] and then trained on a rank-$5$ task — the rank of the pre-training task, its duration and the depth of the factorization decide how well the network reconstructs the unobserved entries of the final task: a sufficiently long pre-training on the higher-rank task impairs the final reconstruction, more so the deeper the network, and, at the sample sizes the source ran, only while the number of observed entries is small (no sensitivity at $3000$ or $4000$ observed entries). The source measures the reconstruction error of the fitted matrix on the final task and says nothing about which interpolating solution is selected.
- The evidence for the impairment is a set of simulations; the source also writes differential equations for the singular values and singular vectors of the factorization and reports that their integration matches the gradient-descent runs before and after the task switch (Section 4.2, Appendix B, and Figure 9 of the source).
- The source states that with a large number of observations the network can eventually learn the correct rank-$5$ task, and shows this for $4000$ observed entries (Section 4.2, Figures 5 and 6).
- The depth dependence in the source's account comes from the exponent of the depth in the singular-value equation (Eq. (10) of the source), which makes larger singular values grow faster and smaller ones slower as the depth grows.
