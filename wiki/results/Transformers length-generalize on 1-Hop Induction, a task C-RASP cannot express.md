---
type: result
summary: Small transformers trained from scratch length-generalize on the 1-Hop Induction task, which C-RASP cannot express, on 5 of 27 causal architectural configurations, each credited through one of its five seeds.
rigor: empirical
provenance: published
source: "[[altabaa2026]]"
locator: "Section 4.2, Iterated retrieval"
assumes: ["[[A task is a family of instances indexed by a size]]", "[[Training on shorter sequences than the test sequences]]", "[[Loss on the answer tokens]]", "[[Cross-entropy loss]]", "[[Trained with AdamW at a constant learning rate and no weight decay]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
about: ["[[Length generalization]]"]
review: draft
---

For every fixed $k \geq 1$ and a fixed alphabet with at least $k+3$ symbols, the final-position output of the $k$-Hop Induction task is not computable in base C-RASP (the paper's Proposition 19). Yet small decoder-style transformers trained from scratch on 1-Hop Induction length-generalize: the paper finds it length-generalizing on 5 of the 27 causal architectural configurations of its main search — three model sizes times nine positional encodings — each credited through one of its five seeds reaching the normalized accuracy threshold at every test size up to the seed's horizon. So on a task that base C-RASP does not express, small transformers trained from scratch do length-generalize on some architectures, which the paper reads as C-RASP's restriction to uniform averaging failing to capture dynamic, content-dependent retrieval (its Section 5).

```quote
Empirically, we find that $1$-Hop Induction is learnable for small transformers trained from scratch, and even length-generalizes on 5 of 27 architectural configurations.
```

## Method

The models are decoder-style transformers with pre-layer normalization, softmax attention and a two-layer feed-forward block, trained from scratch with AdamW at a constant learning rate of $10^{-3}$, batch size 256, and no weight decay, on a cross-entropy loss at the scored positions, which unless stated otherwise is the last token of the input where the model predicts the answer (Appendix B.1 and Appendix A.2). The length-generalization experiment trains each task at one input size and tests at larger sizes, over three model sizes and nine positional encodings, with five random seeds per configuration. Grading is by seed and then by configuration: a seed succeeds at a size if it reaches 90% normalized accuracy there, it is credited only if it succeeds at all five training sizes, and its horizon is the largest evaluation size, starting from 48, up to which it succeeds at every size; a configuration takes the largest horizon among its five seeds, so the credited horizon is always reached by one trained model. A task setting is solved at size $n$ when some configuration of the main search has horizon at least $n$, and is graded Easy if it is solved at $n=256$ (Section 3.1 and Appendix B.3). The task suite covers Boolean functions, indexed retrieval, sparse functions, arithmetic, Dyck languages, $k$-Hop Induction and graph tasks.

## Remarks

- The paper's reading is that C-RASP fails on this task because it does not model content-dependent attention: its selectors depend only on positions, while a hop reads the token at the position the previous hop pointed to. The paper lists soft, content-dependent attention among the features a theory of transformers must capture.
- The result bears on the C-RASP formalization of the [[RASP generalization conjecture]], not on the conjecture itself: the conjecture is about short [[RASP-L program|RASP-L]] programs and trained transformers, and the paper neither states nor tests it. A task outside the expressive power of one language is one setting in which a trained transformer still length-generalizes.
- The 5-of-27 count is of configurations, not seeds, and the credited horizon of a configuration is always reached by one of its five trained models: the paper says of another task that "one of five seeds on one of 27 architectural configurations (medium size, NoPE with a BOS token) length-generalizes on Dyck-$1$ to $n=256$" (its Section 4.2), the same configuration can length-generalize on some seeds and not others, and the configuration takes the largest horizon among its seeds. The paper varies nine positional encodings to control for the effect of the architecture, which it cites others for saying matters for length generalization; it reports one case where an architecture search over positional encodings found a length-generalizing configuration, on Dyck-1 to $n=256$ (its Section 4.2).
- The in-distribution results on the same task are negative for compositions: $k$-Hop Induction is only solved at $n=8$ for $k=2$ and is never solved for $k=3$.
- The source names no initialization distribution or scheme: it reports only that the seed sets the model initialization and the order of the training examples (its Appendices B.2 and B.3), so the initialization is listed as unreported rather than as a condition. The loss is cross-entropy at the scored positions, which unless stated otherwise is the last token of the input, where the model predicts the answer (its Appendix A.2), and the task is one of the paper's suite of algorithmic tasks over a fixed alphabet whose size parameter grows with the input.