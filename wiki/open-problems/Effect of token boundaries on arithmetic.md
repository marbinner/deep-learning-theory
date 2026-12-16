---
type: open-problem
summary: "Can the pattern of errors on longer numbers be derived from how token boundaries align across the operands and the answer?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For decimal addition posed to a frontier language model through its chat API, can the pattern of its errors — which digits of the answer are wrong, by how much, and with what accuracy — be derived from how the token boundaries of the tokenizer fall across the operands and the answer, as the operands and the answer grow in digit length?

## The question

No paper states this question as a conjecture, so there is no conjecture to embed here. The source that comes closest is [[singh2024tokenization]], and it states its own findings as observations, with the mechanism left open: the paper suspects the length-mismatch collapse is "due to the misalignment between input and output tokenizations [...] rather than some carry-related notion of problem difficulty" (Section 4.1), calls the stereotyped "digit 4" error pattern "highly suggestive of some underlying algorithm" while saying that "the mechanism for addition in LLMs remains unclear" (Section 4.3), and asks interpretability researchers to "elucidate the mechanisms behind systematic error patterns" (Section 8). What is missing for a precise statement, as I read the sources, is a law that predicts the location and the magnitude of the errors from the segmentation of the digits — where the token boundaries fall within the operands and within the answer — instead of the two tokenization directions the source compares; the source varies the direction through the prompt and never varies where the boundaries fall for a given digit length, and it never runs the experiment that would settle the question, which it names the "gold experiment": training the same architecture on the same data under different number tokenizations, which it calls intractable in academic settings (Section 8).

The question also has to say which numbers it is about. The source measures on operands of 7 to 9 digits, where every addend is exactly 3 tokens under the tokenizer it studies, and the word "longer" in the question above is my reading of the paper's own framing: its error analysis is about the mismatch between the digit length of the answer and that of the addends, not about the number of digits growing past training. A precise statement must name the digit lengths and the tokenizer it studies, or say what the law is for each.

```figure
id: token-boundaries-in-addition
title: Where the token boundaries fall across the operands and the answer
about: A schematic of the question, not a measurement. Two rows show how the digits of an addition problem are split into tokens: the left row is the tokenizer's native left-to-right segmentation, the right row the right-to-left segmentation the commas enforce. The vertical dashed line marks the boundary between the operands and the answer; in the left row the boundaries fall at different digit positions above and below it, in the right row they fall at the same positions.
frame: 0 .. 26 | 0 .. 5.5
text: (0.3,5.0) | left-to-right | right
text: (0.3,2.0) | right-to-left | right
box: (6.5,3.9) (11.9,4.6) | | grey
box: (11.9,3.9) (17.3,4.6) | | grey
text: (9.2,4.25) | 8302080 | center
text: (14.6,4.25) | 2958473 | center
text: (9.2,3.55) | 8 302 080 | center
text: (14.6,3.55) | 2 958 473 | center
text: (9.2,2.65) | 8302080 | center
text: (14.6,2.65) | 2958473 | center
text: (9.2,1.95) | 8,302,080 | center
text: (14.6,1.95) | 2,958,473 | center
text: (9.2,1.25) | 11260553 | center
text: (14.6,0.55) | 11260553 | center
text: (9.2,0.55) | 11260553 | center
line: (18.1,0) (18.1,4.9) | | grey dashed
text: (18.1,4.9) | the answer starts | below
```

## What is known

The partial results are observations of [[singh2024tokenization]] on closed models evaluated through the OpenAI API, each in one tokenizer and one digit-length range, plus the trained-model results on [[Length generalization (definition)|length generalization]] that bear on the same question from the other side.

![[Right-to-left tokenization of digits improves few-shot addition in frontier LLMs]]

On few-shot decimal addition of 7- to 9-digit operands posed through the OpenAI chat API, comma-enforced right-to-left tokenization of the digits largely improves the accuracy of GPT-3.5 and GPT-4 over the tokenizer's native left-to-right segmentation: 95.6% to 97.8% for right-to-left as the shots grow from 1 to 8, against 68.5% to 75.6% for left-to-right, and the paper reads its controls as showing that the separator itself is not what matters and that the extra tokens do not recover the right-to-left performance.

![[Left-to-right addition accuracy collapses when the answer length differs from the operands]]

On a length-controlled set of 1300 problems, the left-to-right accuracy of GPT-3.5 matches the right-to-left accuracy when the answer's digit length equals one of the addends', and drops to 8.25% when the answer is longer than both addends: the paper suspects the drop may be due to the misalignment between the input and the output tokenizations rather than to some carry-related notion of problem difficulty.

![[Addition accuracy shows no trend with the number of carries under left-to-right tokenization]]

The accuracy under left-to-right tokenization shows no trend with the number of carries in the sum, on subsets with at least 50 problems each, and the paper reads this as showing that the accuracy is not strongly affected by the number of carries, a human notion of difficulty; its carry analysis excludes the problems whose answer length does not match at least one addend, because the model misses 92% of those under left-to-right tokenization, and runs on the remaining length-match problems.

![[Left-to-right addition errors follow a stereotyped digit-4 pattern]]

Under left-to-right tokenization on length-mismatch problems, GPT-3.5's errors are stereotyped: of the length-mismatch problems it gets incorrect — 91.25% of them — it always gets the fourth digit of the answer wrong and always gets the first three right, with the error magnitude only slightly biased toward off-by-one; the pattern is absent under right-to-left tokenization.

![[Addition misses concentrate off-by-one at the last digit of output tokens]]

Nearly all remaining misses under either tokenization direction are off-by-one, and nearly all of them occur in the last digit of an output token, which the paper reads as suggesting that off-by-one errors are more likely across token boundaries than in the middle of a three-digit token.

![[Prompting the model to repeat the problem in right-to-left tokenization recovers addition accuracy]]

Prompted to repeat an L2R problem in R2L tokenization before answering, the model recovers nearly R2L-level accuracy; answering in R2L alone does not recover it, and the paper reads these results as showing that models can convert between tokenizations to solve problems correctly, but do not do so implicitly in the forward pass.

![[Tokenization-dependent addition effects persist in later GPT-3.5 and GPT-4 versions]]

The effect persists across five held-out OpenAI checkpoints: as strong in later GPT-3.5 versions, mitigated but not removed in GPT-4, stronger again in GPT-4 Turbo, with the digit-length mismatch still the main reason for the left-to-right drop in the GPT-3.5 and GPT-4 models on which the length-controlled analysis could be run (gpt-4-0314 had been removed from the API).

The trained-model results on the same task study a different variable. In a decoder-only transformer trained on decimal addition with index hints, forward addition does not length-generalize on instances whose carry chain is longer than any in training, while reverse addition does, and balanced carry sampling makes forward addition generalize ([[Balanced carry sampling makes forward decimal addition length-generalize]]); the reversal result of [[lee2023teaching]] is about sample efficiency at a fixed digit count — the plain format plateaus slightly above 85% even with 10,000 samples while the reverse format needs considerably fewer — and that paper reports no length generalization beyond its training digit counts (Sections 4, 12 and 13). In an encoder trained on five-digit sums, almost every failure on twenty-digit sums has at least three carries in total and, separately, at least two consecutive carries, and larger values of either have no further impact ([[Addition failures concentrate on sums with long carry chains]]) — a finding of one trained configuration, a standard universal transformer with 6 layers, 1024 model dimensions and 16 heads, which reaches 57% accuracy on twenty-digit additions (Figure 6 of [[jelassi2023length]]); Abacus embeddings, combined with standard positional embeddings, extend trained addition from 20 to 120 digits ([[Abacus embeddings extend trained decimal addition from 20 to 120 digits]]), and the paper's separate 120-digit demonstration trains five looped transformer models with Abacus embeddings ([[mcleish2024transformers]], Appendix A.5). These four papers train models from scratch on the task; each uses a fixed tokenization of the digits — [[zhou2023what]] tokenizes every character individually, [[lee2023teaching]] uses character-level tokenization, [[mcleish2024transformers]] a character-level tokenizer, and [[jelassi2023length]] a vocabulary of 15 tokens, one per digit character — and my reading of their methods sections is that none varies the tokenization within its addition experiments; [[singh2024tokenization]] studies closed models through an API, where the direction of the segmentation is varied through the prompt because the API accepts input text and not input tokens (Section 2.2).

## What a solution would have to show

A solution would have to state, for a named tokenizer and a named digit-length range, how the location and the magnitude of the errors of a frontier model on decimal addition follow from where the token boundaries fall across the operands and the answer, with the boundary pattern varied for a fixed digit length. Three things the sources leave out are what such a statement must settle:

1. **The boundary pattern as the variable.** [[singh2024tokenization]] varies the direction of the segmentation — left-to-right against right-to-left — but never varies where the boundaries fall for a given digit length, and the two directions it compares differ in both the direction and the position of the boundaries at once. A law must separate the two: what happens when the boundaries of the answer fall at the same digit positions as those of the operands, and what happens when they do not, at a fixed digit length and a fixed tokenizer.
2. **The location and the magnitude, not only the accuracy.** The stereotyped "digit 4" pattern and the clustering of off-by-one errors at the last digit of a token are observations of where and by how much the model is wrong, on one model and one digit-length range. A statement must say what in the boundary pattern fixes the position of the error within the answer and its magnitude, or say that no such law holds.
3. **A mechanism, not only a prediction.** The paper's own account is a suspicion: the misalignment between the input and the output tokenizations, and the "gold experiment" that would settle it — the same architecture trained on the same data under different number tokenizations — is intractable for the paper (Section 8). A statement about the mechanism must say what in the model the boundaries act on; the wiki holds no trained model of decimal addition in which the tokenization of the digits can be varied while the architecture, the data and the training are held fixed, which is what such a statement needs.

The carry-chain results are each stated in the setting of the trained model that produced them: [[singh2024tokenization]] reports that on length-match problems the accuracy shows no trend with the number of carries (Section 4.2), while the trained-model results report that the carry chain of the sum decides where an encoder trained on five-digit sums fails on twenty-digit sums ([[Addition failures concentrate on sums with long carry chains]]) and that balanced carry sampling makes forward addition length-generalize ([[Balanced carry sampling makes forward decimal addition length-generalize]]). None of the six papers states that it compares its results with the others' — my reading of the papers, not a claim of any of them — and a solution to the question above would have to say, in one setting, what the boundary pattern fixes and what the carry chain fixes.

## Approaches tried

- **Comma-enforced right-to-left tokenization** ([[singh2024tokenization]], Sections 2.2 and 3). Write the numbers with separators every three digits from the right, so the tokenizer segments the digits right-to-left, and compare with the tokenizer's native left-to-right segmentation on the same problems. It went as far as the accuracy up to 20% higher with R2L tokenization of Section 3 and the controls of Sections 3.2 and 3.3, which the paper reads as showing that the separator is not what matters and that the extra tokens do not recover the R2L performance; it stopped at the two directions: the paper varies the direction of the segmentation through the prompt and never varies the tokenizer itself, because the chat API accepts input text and not input tokens, which makes tokenization-varying experiments tricky, so the R2L condition is enforced through the prompt with separators.
- **Prompted conversion between tokenizations** ([[singh2024tokenization]], Section 5). Few-shot prompt the model to repeat an L2R problem in R2L tokenization and then answer it. It went as far as recovering nearly R2L-level accuracy with the repetition, and as far as the control of Section 5.2 showing that answering in R2L alone does not recover it; it stopped at the prompt: the repetition is a change to what the model sees, not to the tokenizer, and the paper reads its results as showing that the model does not convert between tokenizations implicitly in the forward pass.
- **Length-controlled error analysis** ([[singh2024tokenization]], Section 4). Generate 100 problems for each triplet of digit lengths of 7 to 9 digits, and locate and measure every error. It went as far as the stereotyped "digit 4" pattern, the absence of a carry trend, and the off-by-one clustering at the last digit of a token; it stopped at the observation: the paper analyzes where the errors fall under the two directions it compares and does not derive the pattern from the boundary positions, and the log-probability analysis of Appendix D adds the model's uncertainty at the error positions, and reads the digit-4 errors as a magnitude-biased guess between the possible fourth digits, at an entropy — a lower bound, since the API returns only the top 5 logprobs — in line with guessing among the ten tokens.
- **The carry-chain, output-order and position-encoding approaches also discussed in [[Carry propagation in learned addition]]** ([[zhou2023what]], Section 5.1; [[lee2023teaching]], Section 4; [[mcleish2024transformers]], Sections 3.1 and 3.2; [[jelassi2023length]], Section 3 for the position encoding and Section 6.2 for the carry-chain failures). Balanced carry sampling makes forward addition length-generalize under the hard carry evaluation ([[zhou2023what]], Section 5.1); reversing the output digits makes small-transformer addition local and sample-efficient at a fixed digit count, and that paper reports no length generalization beyond its training digit counts ([[lee2023teaching]], Sections 4, 12 and 13); Abacus embeddings, combined with standard positional embeddings, extend trained addition from 20 to 120 digits ([[mcleish2024transformers]], Section 1), and the paper's separate 120-digit demonstration trains five looped transformer models with Abacus embeddings ([[mcleish2024transformers]], Appendix A.5); and relative position embeddings let an encoder trained on five-digit sums reach 99.9% on ten-digit sums, while absolute embeddings do not extrapolate ([[jelassi2023length]], Section 3). The carry article also lists scratchpads ([[lee2023teaching]], Section 6.1) as a fourth approach; the approaches above are those that bear on what varies in the training data or the position representation. My reading is that each of these papers varies one part of its own setup — the carry-chain distribution of the training data, the order of the output digits, or the position representation — and none of the four reports on where the token boundaries fall within a number; each uses a fixed tokenization of the digits and does not vary it within its addition experiments.