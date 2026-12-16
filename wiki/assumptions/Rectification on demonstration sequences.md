---
type: assumption
summary: A pretrained generative Transformer is fine-tuned on sequences of noisy demonstrations to correct their labels, while inference uses a frozen prompted language model.
axis: algorithm
source: "[[kang2024incontext]]"
locator: "Section 2, Section 3.2 and Section 4.1"
review: draft
---

A pretrained generative language model is fine-tuned on sequences of noisy demonstrations to predict their corrected labels, with a negative log-likelihood objective on the label tokens. At inference, a frozen language model is given a prompt of retrieved demonstrations and chooses the candidate label with the smallest negative log-likelihood.

```quote
Subsequently, the demonstrations are concatenated to the input query $x$ as follows $[x_{1},y_{1},\cdots,x_{n},y_{n},x]$, and then it is fed to the frozen LLM to compute the probability distribution.
Note that we focus on text classification tasks where the target label $y$ is in a set of $m$ candidate labels $\{c_{1},\cdots,c_{m}\}$ to simplify our problem.
Thus, we decode the prediction $y$ by comparing the negative log-likelihood of the candidate labels and choose the minimal one.

[...]

To achieve this, we fine-tune a pre-trained generative model (e.g., GPT-2 (Radford et al., 2019)) using negative log likelihood loss on the label tokens.
Unlike baseline methods that perform classification independently for each demonstration, rectification gets a sequence of demonstrations as an input.
Hence, it can reference all retrieved demonstrations and utilize them for noisy label rectification.
```

## Remarks

- The source fine-tunes GPT-2-large for 10 epochs with LoRA and batch size 2 and learning rate 1e-4, using sequences of 10 demonstrations sampled from the clean subset with added label noise (Section 4.1). The evaluated frozen models are GPT2-Neo 2.7B, Llama2-7B and Mistral-7B.
