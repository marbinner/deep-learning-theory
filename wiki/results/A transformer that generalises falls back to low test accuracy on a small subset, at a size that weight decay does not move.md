---
type: result
summary: A transformer trained on all pairs of modular addition and then on a small subset of them loses its test accuracy, and the subset size at which this happens does not depend on the strength of weight decay.
rigor: empirical
provenance: published
source: "[[varma2023explaining]]"
locator: "Section 5.2 and Figure 4; Appendix A.2, Figures 7, 8 and 10(b)"
assumes: ["[[Modular addition task]]", "[[Trained with AdamW and an explicit weight decay]]", "[[Full-batch training]]", "[[Cross-entropy loss]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
about: ["[[Grokking]]"]
supports: ["[[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]]"]
review: draft
---

A one-layer transformer is trained to convergence on all 12,769 pairs of a [[Modular addition task]] modulo 113, where it reaches 100% accuracy, and training then continues on a smaller subset of the pairs. On a small enough subset, test accuracy falls to near zero at convergence while training accuracy stays at 100%. On a large enough subset it stays high. The curves of test accuracy against subset size almost coincide for all strengths of weight decay in the sweep. At intermediate sizes the final test accuracy is middling: about 70% at 800 to 1,000 examples.

On nine other modular and symmetric group tasks, after 100,000 further steps, test accuracy falls below 100% in many cases, often to nearly 0%. For most of these tasks the transition does not depend on weight decay either.

```quote
We train on the full dataset (achieving 100% test accuracy), and then continue training on a smaller subset of the full dataset. We plot test accuracy against reduced dataset size for a range of weight decays. We see a sharp transition from strong test accuracy to near-zero test accuracy, that is independent of weight decay (different coloured lines almost perfectly overlap). [...] For an intermediate dataset size, we see ungrokking to middling test accuracy [...] The results show clear ungrokking, since in many cases test accuracy falls below 100%, often to nearly 0%. For most datasets the transition point is independent of weight decay
```

## Method

The network and the optimizer are those of [[Memorising needs more parameter norm per logit on more data, and the generalising circuit does not]]: a one-layer transformer trained in full batch with [[AdamW]] on the cross-entropy loss. The size of the subset and the strength of weight decay are varied, and test accuracy is read at convergence. Figure 7 shows single runs over training for seven subset sizes between 390 and 1,494, spaced geometrically, with ten seeds each.

## Remarks

- The authors call this `ungrokking`. In the first phase the network sees every pair, so there are no unseen pairs on which generalization could be late, and the experiment itself shows no delayed generalization.
- Figure 4 is described as a sharp transition. When the same kind of runs is sorted by parameter norm, final test accuracy changes smoothly with the number of examples (Figure 10(b)).
- One run from random initialization reaches an accuracy of about 70% with about 2,000 examples. A network that already generalises keeps the same accuracy with 800 to 1,000. The authors conclude that a single critical dataset size is an oversimplified concept (Appendix A.2).
- For [[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]] this is a test of a prediction made in advance, including the independence from the strength of weight decay.
- This wiki's reading: if complexity is the norm needed for given logits, regularised training moves here to the simpler solution, as in [[Grokking occurs when complex solutions are easier to reach than the simple ones regularisation favours]]. But that explanation supposes that the simplest solution generalises best, and on a small subset it does not. The result therefore marks a limit of that supposition, and no relation is recorded.
- This wiki's reading: a drift to the smallest norm among solutions that fit would also carry the network away from the generalising solution once a smaller one fits the subset. The result does not separate the two accounts, and no relation to the drift account is recorded.
