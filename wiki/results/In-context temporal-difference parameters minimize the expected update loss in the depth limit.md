---
type: result
summary: For the sparse looped linear transformer, the norm of the expected temporal-difference update at the in-context temporal-difference parameters tends to zero as the depth grows to infinity.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2025towards]]"
locator: "Section 5, Theorem 2"
assumes: ["[[Discounted Markov reward process]]", "[[Ergodic transition dynamics]]", "[[Prompts that enumerate all states and expected next features]]", "[[Sparse looped linear transformer]]", "[[Pretraining objective is the norm of expected update]]", "[[Depth of the architecture tends to infinity]]"]
uses: ["[[In-context temporal-difference parameters]]", "[[Norm of expected update loss]]"]
quantity: ["[[Norm of expected update loss]]"]
independent-of: [initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Let the environment be a [[Discounted Markov reward process]] with [[Ergodic transition dynamics|ergodic transition dynamics]], let the prompt be built as in [[Prompts that enumerate all states and expected next features]], and let the transformer be the sparse looped linear transformer of [[Sparse looped linear transformer]] with the parameter space of its Eq. (12). Let $J$ be the [[Norm of expected update loss|norm of expected update loss]] and let $\theta_L^{\mathrm{TD}}$ be the [[In-context temporal-difference parameters|in-context temporal-difference parameters]]. Then as the depth $L$ tends to infinity ([[Depth of the architecture tends to infinity]]),

$$\lim_{L\to\infty} J\bigl(\theta_L^{\mathrm{TD}}\bigr) = 0.$$

Because $J$ is a norm and is therefore nonnegative, this says that the in-context temporal-difference parameters are global minimizers of the norm of the expected update loss in the depth limit.

```quote
The theorem below confirms that $\theta_{L}^{\text{TD}}$ is the global optimizer of the NEU loss for the looped Transformer when the number of layers grows to $\infty$.

#### Theorem 2 .

Let the parameter space be $\Theta^{\text{Looped}}$.
Then, it holds that
$\lim_{L\to\infty}J\quantity(\theta_L^\td)=0.$
```

## Proof

The source proves the theorem in Section 5 for the looped parameter space: the expected temporal-difference update of the parameters vanishes as the depth grows, so the norm of the expected update at the in-context temporal-difference parameters tends to zero. The proof uses the layer-wise expressions for the embeddings of the looped transformer and the auxiliary lemmas of Section 5.

## Remarks

- The result is about the pretraining objective for policy evaluation: the in-context temporal-difference parameters minimize the norm of the expected update loss in the limit of depth. It does not by itself establish that gradient-based pretraining converges to those parameters; the source reports that its pretrained transformers produce the parameter configuration $\theta_L^{\mathrm{TD}}$ and speculates that the weights converge to the same place with multi-task TD and MC (Section 6.2).
- The source proves the theorem for the looped parameter space where all layers share one parameter pair; the unlooped parameter space is discussed separately in Section 5.
- The source states a Monte Carlo analogue as its Corollary 1 for multi-task Monte Carlo pretraining.
- The result is independent of the initialization and the algorithm used to optimize the parameters; those parts are listed under `independent-of`. The objective is the norm of the expected update loss, and the data, target, architecture and regime are the conditions of the assumptions named above.
