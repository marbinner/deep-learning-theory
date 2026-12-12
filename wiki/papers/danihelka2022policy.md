---
type: paper
title: "Policy improvement by planning with Gumbel"
authors: [Ivo Danihelka, Arthur Guez, Julian Schrittwieser, David Silver]
year: 2022
venue: "International Conference on Learning Representations (ICLR 2022)"
url: https://openreview.net/forum?id=bERaNdoegnO
summary: Introduces Gumbel AlphaZero and Gumbel MuZero, which plan with the Gumbel-Top-k trick and Sequential Halving, and shows that they keep improving the policy network when training with very few simulations.
review: draft
---

## What it shows

- Introduces Gumbel AlphaZero and [[Gumbel MuZero]], which replace four heuristic mechanisms of AlphaZero's search with mechanisms derived from policy improvement: sampling actions without replacement with the Gumbel-Top-k trick, selecting actions at the root with Sequential Halving, acting with the selected action, and training the policy network towards the improved policy that the completed action values define (Section 1, Sections 2-4, Section 7). The paper also proposes a fifth, selecting actions at non-root nodes in proportion to that improved policy, and uses it in the variant Full Gumbel MuZero (Section 5, Section 7, Figure 7).
- Proves that planning with the same Gumbel variables in the top-k selection and the final action selection improves the policy in expectation when the action values are known (Section 3.3, Appendix B), and that the policy built from the completed action values improves it too (Appendix C).
- Defines Gumbel MuZero as MuZero with the root of its search changed to Sequential Halving with Gumbel and with the policy loss computed from completed Q-values (Section 7).
- Reports that on 9x9 Go Gumbel MuZero learns reliably from as few as two simulations per move, where MuZero fails to learn from 16 or fewer, and that it matches or exceeds MuZero on 19x19 Go and matches the state of the art on Atari (Sections 7.1-7.3, Figures 2, 4 and 5).
