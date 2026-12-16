---
type: result
summary: Under final-answer supervision, MR-Loop and DR-Loop looped transformers length-generalize by distinct recurrent mechanisms but both become unreliable at extreme depth through state degradation and limited self-correction.
rigor: empirical
provenance: published
source: "[[liang2026beyond]]"
locator: "Abstract, Sections 4 and 5"
assumes: ["[[Sequential composition task]]", "[[Outcome-only supervision]]", "[[Looped transformer (definition)]]"]
unreported: [initialization, algorithm]
shows: []
architectures: ["[[Transformers]]"]
about: ["[[Looped transformers]]"]
review: draft
---

Under final-answer-only supervision on sequential composition tasks, two looped transformer configurations length-generalize through distinct recurrent mechanisms: the matched-recurrence model (MR-Loop, with input reinjection at every pass and loss after as many passes as input tokens) updates an intermediate state at a fixed readout position while advancing relation selection through adjacent-token interactions and a transferable progress cue, whereas the decoupled-recurrence model (DR-Loop, with no reinjection and a separately sampled recurrence depth) propagates intermediate states across token positions as an advancing frontier. Both mechanisms become unreliable at greater depths: the readout state and progress cues degrade in MR-Loop, state propagation becomes less reliable in DR-Loop, and limited self-correction allows local errors to persist and compound (Section 4; Section 5; abstract).

```quote
Attention analysis, intermediate-state decoding, and causal interventions reveal distinct mechanisms learned under final-answer supervision. MR-Loop updates an intermediate state at a fixed readout while advancing relation selection through adjacent-token interactions and a transferable progress cue. DR-Loop instead propagates intermediate states across relation positions, forming an advancing computational frontier. However, both mechanisms become unreliable at greater depths: MR-Loop exhibits degradation of its readout state and progress cues, while DR-Loop exhibits declining reliability of state propagation. Limited self-correction allows local errors to persist and compound.
```

## Method

Both models reuse a stack of three GPT-2 blocks with two attention heads per block, width 256 and no positional embeddings (Section 3.1; Appendix A). MR-Loop follows Fan et al. (2025): it starts from a zero residual, adds the input embedding at every pass, is supervised after as many passes as input tokens, and uses a length curriculum from 3 to 12 (Appendix A.1). DR-Loop follows Kohli et al. (2026): it embeds the input once, applies the shared block without reinjection, samples its recurrence depth independently as a clipped Poisson with mean 4 on the interval 2 to 8, and raises the composition depth only after in-distribution accuracy crosses 0.95 (Appendix A.2). Both receive final-answer supervision only, with no loss on intermediate states (Section 3.2; Appendix A). The three task families are polynomial iteration, finite-state composition and knowledge-graph traversal (Section 3.2, Table 1). Mechanistic analysis focuses on knowledge-graph models trained on inputs up to length 12 and evaluated on longer sequences, with attention analysis, logit-lens decoding of intermediate states and causal interventions (Sections 4 and 5; Appendices B to G). The source reports no optimizer or initialization distribution in the main text.

## Remarks

- The two configurations differ not only in recurrence scheduling but also in input reinjection, normalization, masking and readout, so the mechanistic comparison is between complete training configurations rather than a controlled one-factor ablation (Section 3.1; Appendix A.3).
- The source also reports that extreme-length failure arises from coupled state degradation and limited self-correction, and that successful length generalization does not imply faithful step-by-step recovery of intermediate states: both models can exploit task structure and solve extrapolated instances without consistently representing every intermediate state (Sections 5 and 6; Appendices H and I).
- The source does not report optimizer, learning rate or initialization in the main text, and the analysis focuses on knowledge-graph checkpoints with additional task configurations in the appendices (Section 4; Appendices I and J).
