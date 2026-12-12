---
type: paper
title: "Looped Transformers as Programmable Computers"
authors: ["Angeliki Giannou", "Shashank Rajput", "Jy-Yong Sohn", "Kangwook Lee", "Jason D. Lee", "Dimitris Papailiopoulos"]
year: 2023
venue: "International Conference on Machine Learning (ICML 2023), PMLR 202:11398-11442"
arxiv: "2301.13196"
summary: Constructs looped transformers that run SUBLEQ and FLEQ programs with constant depth, and shows a 13-layer transformer run recurrently implements iterations of SGD on linear models and two-layer networks.
review: draft
---

## What it shows

- Constructs a looped transformer of nine layers, two heads and width $O(\log s + N)$ that runs SUBLEQ programs, a one-instruction set computer with subtract-and-branch, where the depth does not grow with the length of the program (Lemma 4).
- Constructs a "Unified Attention Based Computer" (FLEQ) of $9 + \max_i l_i$ layers whose instructions apply any of $M$ transformer-implemented functions and branch conditionally, so that running it recurrently $T$ times runs $T$ instructions of any program (Theorem 2).
- Shows a 13-layer, 1-head transformer of dimensionality $O(\log(\mathcal{D}) + d)$ implements $T$ iterations of stochastic gradient descent on a linear model, with error $\varepsilon$ and the step size given as input (Lemma 14), and the same for SGD with backpropagation on a two-layer neural network (Lemma 15); arbitrary loss derivatives need $\mathrm{poly}(T\mathcal{D})$ heads (Remark 4).
- The input sequence acts as a punchcard of scratchpad, memory and instruction sections, so the program counter is kept in the sequence and the same weights are reused at every step (Figure 6, Algorithm 1).

> [!notation]
> - $s$ — the length of the input sequence of the emulated computer, proportional to the length of the program and the memory it uses; the source writes it `n`, and the wiki's $n$ is the number of training examples.
> - $N$ — the number of bits used to store each integer of the emulated computer.
> - $M$ — the number of transformer-implemented functions the FLEQ computer offers.
> - $T$ — the number of instructions run, i.e. the number of times the transformer is looped.
> - $D$ — the number of data points in the in-context regression problem; the source writes it `\mathcal{D}`.
> - $\varepsilon$ — the error of the SGD emulation, controlled by the temperature $\lambda$ and the constants of the proof (Remark 4); the source writes it `\epsilon`.
> - $\mathrm{poly}$ — a quantity bounded by a polynomial in its arguments; the source writes it `poly`.

## Limits

The constructions are explicit weights, not a training procedure: nothing is proved about whether gradient descent finds them, and the paper runs no experiments of its own — it hardcodes the weights (Section 1) and lists experimental validation as an open problem (Section 10). The emulated computers store integers of $N$ bits and the programs are written in the reduced instruction languages, so the results say what a programmed transformer can run, not what a trained one computes on natural data. The error $\varepsilon$ of the SGD constructions is controlled by the temperature $\lambda$ and the constants of the proof (Remark 4), and the number of heads grows with the program length for arbitrary loss derivatives.