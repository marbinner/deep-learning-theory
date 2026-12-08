---
type: result
summary: In a one-layer transformer on modular addition with limited data, grokking does not occur without weight decay, and dropout can replace weight decay while an L1 penalty does not in the runs reported.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Section 5.3 and Appendix D.1"
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For a one-layer transformer trained on addition modulo 113 with $30\%$ of the input pairs, removing weight decay prevents grokking within the training budget: the test loss does not fall late in training, and the excluded loss does not rise, which indicates that the Fourier circuit is not formed at all. With weight decay present, the timing of grokking depends on the amount of training data: less data leads to later grokking, and with enough data, at least $60\%$ of the pairs, the network generalizes immediately and there is no delay to explain.

Other regularizers are not equivalent. Dropout on the multilayer-perceptron neurons at rate 0.2 or 0.5 induces grokking in all three seeds tried, while an L1 penalty at strength 1, 10 or 100 does not grok in the runs reported. The proposed reading is that both weight decay and dropout spread computation across units, which the Fourier algorithm needs, whereas an L1 penalty makes the network sparse in the neuron basis and therefore less sparse in the Fourier basis.

## Method

The experiments vary one training detail at a time around the mainline setup: a one-layer ReLU transformer without LayerNorm, dimension 128, four heads of dimension 32, a multilayer-perceptron width of 512, full-batch AdamW with learning rate $0.001$, and 113 as the prime. The weight-decay runs use $\lambda = 0$, $0.3$, $1$ or $3$; the dropout runs use rate 0.2, 0.5 or 0.8; the L1 runs use strength 1, 10 or 100, applied without decoupling from the Adam update. Each setting is run with three seeds. Grokking is read from the train and test loss curves and from the excluded loss, with the same budget of 40,000 epochs unless stated otherwise.

## Remarks

The statement is about this task and architecture. The paper notes that grokking has been reported without weight decay elsewhere, and that in its own setting the slingshot mechanism of gradient-scale imbalance is not necessary for grokking when weight decay is present. The claim that L1 fails is empirical, over the three strengths tried, and the paper states the mechanism behind it as a conjecture.
