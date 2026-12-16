---
type: assumption
summary: Rectification fine-tunes a pretrained generative model with negative log-likelihood loss on the label tokens of sequences of noisy demonstrations.
axis: objective
source: "[[kang2024incontext]]"
locator: "Section 2 and Section 3.2"
review: draft
---

Rectification fine-tunes a pretrained generative language model on sequences of noisy demonstrations with negative log-likelihood loss on the label tokens. At inference, a frozen language model is prompted with retrieved demonstrations and selects the candidate label with the smallest negative log-likelihood.

```quote
Subsequently, the demonstrations are concatenated to the input query $x$ as follows $[x_{1},y_{1},\cdots,x_{n},y_{n},x]$, and then it is fed to the frozen LLM to compute the probability distribution.
Note that we focus on text classification tasks where the target label $y$ is in a set of $m$ candidate labels $\{c_{1},\cdots,c_{m}\}$ to simplify our problem.
Thus, we decode the prediction $y$ by comparing the negative log-likelihood of the candidate labels and choose the minimal one.

[...]

We now propose our main method rectification, which processes multiple noisy demonstrations at a time.
As shown in Figure 2, rectification receives a sequence of noisy demonstrations and outputs a sequence of corrected labels.
To achieve this, we fine-tune a pre-trained generative model (e.g., GPT-2 (Radford et al., 2019)) using negative log likelihood loss on the label tokens.
```

## Remarks

- The source fine-tunes GPT-2-large for 10 epochs with batch size 2, learning rate $10^{-4}$ and LoRA on sequences of 10 demonstrations built from the clean subset with added label noise (Section 4.1).
