---
type: result
summary: "In TinyStories pretraining with a single sequence revisited every 40 gradient steps, standard training shows high-amplitude learning-forgetting cycles of the sequence's loss late in training."
rigor: empirical
provenance: published
source: "[[ghosal2025memorization]]"
locator: "Section 5.4, Figure 7"
assumes: ["[[TinyStories]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [initialization, algorithm]
shows: ["[[Memorization of training data]]"]
quantity: []
uses: []
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Train a transformer on TinyStories with one repeated sequence observed every 40 gradient steps, and track the training loss on that sequence across training. Late in training, standard training shows high-amplitude learning-forgetting cycles of the sequence's loss, and under MemSinks — the same setup with memorization redirected into per-sequence sink neurons — the cycles have lower amplitude and the sequence's loss stays lower. The measurement is a single training run per scheme at one repetition interval; the source reports no error bars and no second interval.

```quote
We first study the learning dynamics of the memorization sinks. We rerun our TinyStories pretraining setup with a single repeated sequence that is observed every 40 gradient steps. We track the loss of this sequence over the course of training for both standard training and MemSinks. [...] We see that later in training, standard training continues to experience high-amplitude learning/forgetting cycles. MemSinks, on the other hand experiences less such fluctuations, maintaining a lower train loss on the repeated sequence.
```

## Method

The setup is the paper's TinyStories pretraining (100 stories repeated 128 times, plus 20,000 unrepeated sequences) rerun with a single repeated sequence observed every 40 gradient steps (Section 5.4). The tracked quantity is the training loss of the repeated sequence; under MemSinks it is computed with the sequence's assigned memorization neurons activated. The comparison is one run of standard training against one run of MemSinks, with the cycle amplitude read off the loss traces of Figure 7.

## Remarks

- The source presents the cycle experiment and [[Standard training forgets a memorized sequence in proportion to the intervening steps]] together in Section 5.4, as showing that forgetting grows with the number of intervening steps.
- The source reports the pretraining setup's architecture and hyperparameters in its Appendix B (a GPT-2-Medium-like model of approximately 344M parameters, learning rate and weight decay tuned over sets, minimum learning rate a tenth of the maximum, early stopping on the validation loss), and the experiment reruns that setup; what it does not report is the initialization of the single repeated sequence, the optimizer's name, or any change of schedule for the rerun.