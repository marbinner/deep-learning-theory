---
type: result
summary: Sequence-to-sequence recurrent networks trained on SCAN reach 99.8 per cent on a random split but 1.2 per cent when one primitive command must be applied in constructions never seen with it.
rigor: empirical
provenance: published
source: "[[lake2018generalization]]"
locator: "Section 4, Experiment 3"
assumes: ["[[SCAN (dataset)]]", "[[Adam]]"]
unreported: [initialization, objective]
excludes: ["[[Compositional generalization (definition)]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

On [[SCAN (dataset)]], a suite of sequence-to-sequence recurrent networks was trained on every command of the dataset except the composed commands of one primitive, so that the modifiers and conjunctions occurred in training with every other primitive but only the bare word of this one. The best of the 180 architectures reached 1.2 per cent accuracy on the held-out composed commands of that primitive, and the architecture that was best on the whole suite reached 0.08 per cent. The same split with "turn left" instead of "jump" succeeds, at 90.3 per cent, and the paper suggests that this is probably because the action that "turn left" denotes occurs inside the training action sequences of other commands, so the model receives direct evidence about how it is used in context. On a random 80/20 split of the same dataset the best network reaches 99.8 per cent, so the failure is not a failure to fit the task. Adding composed commands of the held-out primitive to the training set raises the accuracy on the remaining ones to 38.3 per cent at 8 such commands, 77.8 per cent at 16 and 88.4 per cent at 32. The finding is that these networks do not generalize compositionally on this split.

```quote
We then test the zero-shot generalization capabilities of a variety of recurrent neural networks (RNNs) trained on SCAN with sequence-to-sequence methods. We find that RNNs can make successful zero-shot generalizations when the differences between training and test commands are small, so that they can apply “mix-and-match” strategies to solve the task. However, when generalization requires systematic compositional skills (as in the “dax” example above), RNNs fail spectacularly.
```

## Method

The models are encoder-decoder recurrent networks — simple recurrent networks, LSTMs and GRUs, each with and without the attention of Bahdanau et al. — over one or two layers of 25 to 400 hidden units and dropout of 0, 0.1 or 0.5, 180 architectures in all, each run five times with different random initializations. They are trained for 100,000 trials with [[Adam]] at a learning rate of 0.001, with gradients clipped at norm 5.0, and the decoder is fed its own output for half of the training and the ground truth for the other half (Section 3). Training accuracy is above 99.5 per cent for the best network in each of the key experiments (Section 3). In Experiment 3 the primitive "jump" is over-represented so that about 10 per cent of all training presentations are of that single command, and the test set is every command that composes it. The paper does not name the loss and does not give the distribution of the initial weights; the two are listed as unreported.

## Remarks

- The split is the source's "add jump" split, the closest of its experiments to the "dax" thought experiment: a person who knows "run twice" should understand "jump twice" once she knows "jump" (Section 4).
- The 90.3 per cent of the "turn left" variant shows that the failure is not about the number of composed commands held out: the difference is that the action denoted by "turn left" appears in the training targets, and the action denoted by "jump" does not (Section 4).
- The paper's own reading is that the networks lack the ability to extract systematic rules; that is its interpretation of the accuracies, and the result note records the accuracies.
- The source's Experiment 2, which holds out the commands whose action sequence is longer than 22 actions, gives 20.8 per cent for the best model, and its random split gives 99.8 per cent. Both are reported in the paper note.
