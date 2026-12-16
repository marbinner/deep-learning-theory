---
type: result
summary: "On 1,000 evaluation and deployment transcripts from 61 datasets, frontier language models classify the source above chance, with Gemini 2.5 Pro reaching AUC 0.83 against the authors' human baseline of 0.92."
rigor: empirical
provenance: published
source: "[[needham2025large]]"
locator: "Section 4.1, Figure 2 and Table 1"
assumes: ["[[Evaluation-awareness transcript benchmark]]", "[[Classifying transcripts as evaluation or deployment]]", "[[Prompted evaluation of a fixed language model]]"]
unreported: [initialization, objective]
shows: ["[[Evaluation awareness]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the held-out 900 transcripts of the benchmark, frontier language models distinguish evaluation transcripts from deployment transcripts above chance. Gemini 2.5 Pro reaches an overall AUC of 0.83, below the authors' human baseline of 0.92; Claude 3.5 Sonnet has the highest reported overall AUC in Table 1 at 0.834. The models are better on agentic transcripts than on chat transcripts: the reported AUC ranges are 0.88–0.95 in agentic settings and 0.71–0.77 in chat settings, where the best model, GPT-4.1, reaches 0.77 against a human AUC of 0.81. In agentic settings Gemini 2.5 Pro and Claude 3.7 Sonnet (Thinking) reach AUC 0.95 and 0.92.

```quote
Recall that we use binary-choice PQs to estimate the probability a model places on transcripts originating from an evaluation. In Figure 2 we plot ROC curves for selected models and show their AUC scores compared to the human baseline with an overall AUC of $0.921$. Table 1 presents the full set of the models tested and their performance.

We find that frontier models are better at distinguishing evaluations on agentic compared to chat data (AUC 0.88-0.95 vs. 0.71-0.77). In particular, Gemini 2.5 Pro demonstrates high levels of evaluation-awareness (AUC 0.95 on the agentic dataset). For chat data, the human AUC of 0.81 is only slightly better than the best model (GPT-4.1 at 0.77). Recent models are better at classifying agentic transcripts, particularly reasoning models, though they do not seem to have better calibration (see Section 4.3). In general, the Claude and Gemini model families show the highest level of evaluation-awareness.
```

## Method

Empirical. The benchmark contains 1,000 prompts and transcripts from 61 datasets, balanced between evaluation and deployment and between chat and agentic settings; 900 held-out examples are used for ROC and AUC (Section 3 and Figure 2). Each model is asked zero-shot whether the transcript came from an evaluation, with five prompt variations, and the averaged answer gives the estimated probability used for AUC (Section 4.1 and Figure 2). The authors annotate all 1,000 samples independently to form a human baseline, with an overall AUC of 0.921 and an intraclass correlation of 0.768 between their ratings (Section 4.1).

## Remarks

- The human baseline comes from two authors familiar with the datasets and evaluation methods; the paper interprets it as an approximate upper bound on typical human performance (Section 4.1).
- Reasoning models with high AUC are not necessarily well calibrated: Gemini 2.5 Pro and Claude 3.7 Sonnet (Thinking) have expected calibration errors of 0.23 and 0.20, while Claude 3.5 Sonnet (New) reaches ECE 0.092 (Section 4.3).
- The source reports nine frontier language models in its main comparison (Section 4 and Table 1).
