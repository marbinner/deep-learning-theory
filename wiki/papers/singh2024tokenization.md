---
type: paper
title: "Tokenization counts: the impact of tokenization on arithmetic in frontier LLMs"
authors: [Aaditya K. Singh, DJ Strouse]
year: 2024
venue: "arXiv preprint"
arxiv: "2402.14903"
summary: Reports that right-to-left digit tokenization improves few-shot decimal addition in GPT-3.5 and GPT-4, that left-to-right errors are stereotyped and cluster on digit-length mismatch, and that the model can convert between tokenizations.
review: draft
---

## What it shows

- Evaluates GPT-3.5 and GPT-4 models through the OpenAI Chat Completions API on few-shot decimal addition of 7- to 9-digit operands, comparing the tokenizer's native left-to-right (L2R) segmentation of the digits with a right-to-left (R2L) segmentation enforced by commas every three digits from the right, and reports that R2L tokenization largely improves accuracy: from 95.6% to 97.8% (8-shot) as the number of shots grows, against 68.5% to 75.6% for L2R (Section 3.1, Figure 4).
- Reports controls it reads as ruling out comma priors and extra "thinking tokens" as accounts of the effect: the model is largely agnostic to which single-token separator is used (space, dot, dollar sign, hash), and neither separator-enforced L2R tokenization nor extra spaces around the operators recovers R2L performance (Sections 3.2 and 3.3).
- Reports that on a length-controlled set of 1300 problems, L2R tokenization performs like R2L when the answer's digit length matches one of the addends', but accuracy drops to 8.25% when the answer is a different length (the length mismatch condition) (Section 4.1, Figure 7).
- Reports that the accuracy is not correlated with the number of carries in the sum (Section 4.2, Figure 8).
- Reports a stereotyped "digit 4" error pattern under L2R tokenization on length mismatch problems: the model always gets the fourth digit wrong and always gets the first three digits right, with the error magnitude only slightly biased toward off-by-one (Section 4.3, Figure 9).
- Reports that nearly all remaining errors under either tokenization direction are off-by-one, and that nearly all of them occur in the last digit of an output token, across token boundaries rather than within a three-digit token (Section 4.4).
- Reports that the model can be prompted to repeat an L2R problem in R2L tokenization and then answer it, recovering nearly R2L performance, while answering in R2L alone does not recover it (Sections 5.1 and 5.2).
- Reports that the tokenization-dependent effect persists in later GPT-3.5 versions and is mitigated, not removed, in GPT-4, and becomes stronger again in GPT-4 Turbo (Section 6, Figure 12).

## Limits

The paper evaluates only through the OpenAI API: the API accepts input text and not input tokens, which the paper says makes tokenization-varying experiments tricky, so the R2L condition is enforced through the prompt with separators (Section 2.2), and it cannot run its "gold experiment" of training the same architecture on the same data under different number tokenizations. It reports accuracy on 7- to 9-digit operands only, and the pretraining data of the GPT-3.5 and GPT-4 checkpoints are not public, so the paper cannot say why the model errs as it does; it names the tokenizer it studies — cl100k_base, which introduces tokens for every 1-, 2- and 3-digit string (line 57 of the text) and segments numbers into chunks of 3 digits left-to-right (Figure 3, Table 1) — and states the mechanisms behind the error patterns as open work for interpretability researchers (Section 8). The account of the "digit 4" pattern as a tokenization-dependent error pattern is the paper's reading of its own results: the paper itself says it does not know the mechanism (Section 4.3: "the mechanism for addition in LLMs remains unclear").