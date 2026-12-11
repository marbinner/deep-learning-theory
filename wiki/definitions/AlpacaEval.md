---
type: definition
kind: object
family: benchmark
summary: A benchmark that scores instruction-following models by the win rate of an LLM judge over a reference model on a fixed set of 805 instructions.
source: "[[dubois2024length]]"
locator: "Section 2, \"AlpacaEval\" and \"Setup\""
measures: the probability, averaged over the instructions of the evaluation set, that an LLM judge prefers the response of the evaluated model to the response of a reference model; a higher win rate is meant to show that the model is the better instruction follower
domain: [language]
metric: "The win rate: the expected probability, over the 805 instructions, that a GPT-4-based evaluator prefers the response of the evaluated model to that of the reference model. The leaderboard also reports a length-controlled win rate, predicted from a logistic regression of the judge's preferences on the model, the difference in response lengths and the instruction, with the length term set to zero."
items: 805
review: draft
---

**AlpacaEval** is a benchmark of instruction-following language models in which an automatic evaluator, an LLM, compares the response of an evaluated model with the response of a reference model on a fixed set of 805 instructions and reports the expected probability that it prefers the evaluated model. The instructions were chosen to be representative of user interactions on the Alpaca web demo. For an instruction $x$, let $z_c(x)$ and $z_r(x)$ be the responses of the evaluated model $c$ and the reference model $r$, and let $a(x, z_c, z_r) \in [0, 1]$ be the probability that the evaluator prefers the response of $c$. The win rate is the expected preference over the instructions,

$$\mathrm{winrate}(c,r) = 100 \cdot \mathbb{E}_{x}\bigl[a\bigl(x, z_c(x), z_r(x)\bigr)\bigr],$$

so that it lies between $0$ and $100$, the reference model scores $50$ against itself, and swapping the two models replaces the score by $100 - \mathrm{winrate}(c,r)$. A length-controlled win rate is also reported, which fits a logistic regression to the judge's preferences with terms for the model, the difference in response lengths and the instruction, and predicts the win rate with the length term set to zero.

> [!notation]
> - $c$ — the evaluated model, whose win rate the benchmark reports.
> - $r$ — the reference model, against which the evaluated model is compared.
> - $z$ — a response: $z_c(x)$ and $z_r(x)$ are the responses of the evaluated and the reference model to the instruction $x$.
> - $a(x, z_c, z_r)$ — the probability, given by the automatic evaluator, that it prefers the response of the evaluated model to that of the reference model.
> - $\mathrm{winrate}(c,r)$ — the win rate of model $c$ over reference model $r$, in percent.

```quote
AlpacaEval is an LLM-based automated evaluation metric – it operates on a fixed set of 805 instructions chosen to be representative of user interactions on the Alpaca web demo (Taori et al., 2023). For each instruction, both a baseline model $b$ (currently GPT-4 turbo) and the evaluated model $m$ produce responses. A GPT-4 turbo-based evaluator then compares the responses head-to-head and outputs the probability of preferring the evaluated model. A win rate is then computed as the expected probability that the auto-evaluator prefers the evaluated model’s output on the 805 instructions. This win rate serves as a performance measure of the evaluated LM chatbot.
```

## Remarks

- The paper writes `b` for the reference model, `m` for the evaluated model, `f` for the auto-annotator and `z_b`, `z_m` for their responses; this note writes $r$, $c$, $a$, $z_c$ and $z_r$, because $m$ is the width and $f$ the model in the wiki's notation. The instruction is the wiki's input $x$.
- The paper's limitations section says that its experiments cover AlpacaEval alone, which uses a set of relatively simple English instructions and one particular prompt for the LLM judge, and that it does not solve the other issues that arise from the use of an LLM judge (Section 5). It also reports that LLM judges show some preference for their own outputs, although the ranking of the models it compared did not change with the judge (Table 2).
- AlpacaEval was originally designed as a development metric for the Alpaca instruction-following model and the AlpacaFarm simulator; the paper says that the order of the two responses is randomized, but that length and style effects were not controlled for in the original metric (Section 2).
