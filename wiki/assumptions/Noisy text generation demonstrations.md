---
type: assumption
summary: In-context text generation prompts draw demonstrations from an annotated dataset whose outputs may be corrupted by irrelevant or relevant label noise.
axis: [data, target]
source: "[[gao2024noise]]"
locator: "Section 2.2"
review: draft
---

In text generation, a prompt's demonstrations are input-output pairs drawn from a large annotated dataset whose output for an input can be corrupted. The noise is either irrelevant, generated independently of the input, or relevant, plausible for the input but incorrect.

```quote
Given a large-scale dataset with noisy annotations $\tilde{\mathcal{D}}=\{(\bm{x}_{j},\tilde{\textbf{y}}_{j})\}_{j=1}^{N}$, the selected demonstration might contain mismatched input-output pairs $(\bm{x},\tilde{\textbf{y}})$, i.e., the output $\tilde{\textbf{y}}$ might be not a correct answer to the input $\bm{x}$. Conditioned on the noisy demonstrations, the generation of output via ICL is made as

$$\textbf{y}_{test}\sim\mathcal{P}_{LLM}(\textbf{y}_{test}\mid\{(\bm{x}_{i},\tilde{\textbf{y}}_{i})\}^{K}_{i=1},\bm{x}_{test}).$$

(2)

In the real world, noisy annotations may arise from unintentional mistakes or limited knowledge, resulting in various types of noise in the demonstrations. In this work, we define two categories of noisy annotations based on the input-output relevance, as follows:

Irrelevant noise assumes that the generation of noisy annotations is conditionally independent of inputs. For example, crowdsource workers may make mistakes accidentally, introducing random words or sentences in annotations. This can be simulated by reconstructing the output with random words from a subset that does not contain tokens presented in the original input-output pairs.

Relevant noise is a more realistic setting where the corrupted output is relevant to the inputs despite its incorrectness. This type of corruption may occur due to the limited knowledge of annotators and LLMs. We simulate the relevant noise by generating related yet incorrect outputs using ChatGPT-4.
```
