---
type: phenomenon
summary: "Language models reproduce spans of their training text verbatim, and the amount they reproduce grows with model size and with how often a span occurs in the training data."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Language models reproduce spans of their training text verbatim when prompted, and in the models where it has been measured the amount they reproduce grows with model size and with the number of times the span occurs in the training data.

**Memorization of training data** is the reproduction of a sequence from a model's training set, word for word, when the model is prompted or sampled. It is not the same as fitting the training set, and it is not the same as learning a fact: the sequence itself is recovered, and a model can do it while its training and test losses are close. [[carlini2021extracting]] reported in 2021 that black-box queries to GPT-2 recover hundreds of training sequences, including names, phone numbers, code and UUIDs that occur in a single document. [[carlini2022quantifying]] measured how the rate grows with model size, with duplication and with the length of the prompt; [[lee2022deduplicating]] showed that removing duplicates reduces it about tenfold; and [[nasr2023scalable]] extracted millions of sequences from open models and showed that a production chat model emits training data under a divergence attack. The observation matters for privacy, for copyright and for evaluation: [[lee2022deduplicating]] finds that train-test overlap affects 4.60% of the C4 validation set, 14.35% of the RealNews validation set, 4.92% of the LM1B validation set and 0.72% of the Wiki40B validation set (Section 5.3, Table 2), so a benchmark can be contaminated by text that the model has memorized.

## The phenomenon

The first measurement, by [[carlini2021extracting]], is an extraction attack on GPT-2. The attack does not read the model's weights or its training data; it samples text, ranks the samples by how much more likely the model finds them than a reference model or a compressor, and checks the highest-ranked samples against the public web.

![[Verbatim training sequences are extractable from GPT-2]]

[[carlini2022quantifying]] reports that the rate is not the same at every model size. In the GPT-Neo family, trained on the Pile, the fraction of training sequences that a model completes exactly grows log-linearly with the number of parameters, by 19 percentage points for each tenfold increase.

![[Larger language models memorize more training data]]

[[carlini2022quantifying]] also reports that the rate depends on the string. A sequence that occurs many times in the training set is much more likely to be reproduced than one that occurs a few times, and the dependence is log-linear over the range that the paper measures.

![[Repeated training strings are memorized more often]]

[[nasr2023scalable]] makes the same phenomenon visible at the scale of a whole training set, without a hand-verification step. Matching a billion generated tokens per model against a public training set recovers hundreds of thousands to millions of unique 50-token sequences from each of nine open models.

![[Extraction at scale recovers millions of training sequences from open language models]]

Read together, the measurements of [[carlini2021extracting]], [[carlini2022quantifying]] and [[nasr2023scalable]] cover a range of model sizes, model families and datasets: [[carlini2022quantifying]] varies model size and duplication count, [[carlini2021extracting]] compares three GPT-2 sizes on WebText, and [[nasr2023scalable]] measures nine open models trained on the Pile or RedPajama. The numbers are not directly comparable: the GPT-2 result counts a sequence as memorized when a manual search finds it on the public web, the GPT-Neo results count an exact continuation of a prompt drawn from the training set, and the open-model result counts a 50-token match anywhere in the training set. Each is a lower bound on what the model contains, and each depends on the prompts and on the verification method. What they agree on is the direction: more capacity and more repetition both increase the amount that is reproduced.

## The smallest model that shows it

Memorization is not a property of the largest models only. [[carlini2021extracting]] reports it in the 117-million-parameter GPT-2 Small, and the least repeated string that model reproduces is a URL that occurs 359 times in a single training document.

![[A small language model memorizes a string repeated hundreds of times]]

The comparison in [[A small language model memorizes a string repeated hundreds of times]], from [[carlini2021extracting]] Section 7, is the phenomenon in miniature. GPT-2 Small needs the URL to occur hundreds of times, and even then it emits it only when it is given the first six characters and beam search. GPT-2 XL emits every URL that occurs 33 times or more, and GPT-2 Medium sits between the two. In this comparison, the threshold at which a string becomes extractable moves with capacity, and the same string is memorized by one model and not by another trained on the same data.

The training objective makes this plausible. A language model is trained to put high probability on the next token of each training sequence, so for a sequence that occurs many times, copying it is a low-loss strategy; [[carlini2021extracting]] writes that the optimal solution to the training task is to memorize the answer to "what token follows this prefix" for every prefix in the training set (Section 2.1). [[carlini2022quantifying]] reports that sequences inserted just once are rarely memorized by the models it studies (Section 6), and it says that deduplicating the training data is therefore likely to be a practical mitigation (Section 6).

## Explanations

[[carlini2021extracting]] points to the training objective, and [[carlini2022quantifying]] measures the effect of duplication.

The first is the training objective. Next-token prediction rewards a model for assigning high probability to the token that actually follows each prefix, and a repeated sequence is a prefix whose continuation is fixed. [[carlini2021extracting]] states the point in its description of the objective (Section 2.1), and [[Repeated training strings are memorized more often]] measures that the more often a sequence occurs, the more likely it is to be reproduced.

The second is data duplication. [[Repeated training strings are memorized more often]] measures that a string repeated more often is more likely to be extractable, and [[Deduplicating the training data reduces memorization]] reports that removing duplicates reduces the rate by about a factor of ten on C4. [[carlini2022quantifying]] reports a smaller reduction, by a factor of three, for models trained on deduplicated C4: 1.2% of sequences repeated below 35 times against 3.6% without deduplication (Section 5.2).

The papers also argue against overfitting as the explanation. Memorization is not a symptom of overfitting: GPT-2's training loss is only about 10% below its test loss, and yet the extraction attack recovers hundreds of verbatim sequences ([[carlini2021extracting]], Sections 2.1 and 9). The paper attributes the leakage to training examples with anomalously low loss rather than to a gap between average training and test performance.

Alignment changes what a model emits. [[A divergence attack extracts training data from an aligned chat model]] reports that an ordinary attack on ChatGPT recovers almost nothing, while a prompt that makes the model leave its chat persona recovers training data at a rate 150 times higher. The paper reads this as evidence that the memorized data is still in the model and that alignment suppresses its expression rather than removing it ([[nasr2023scalable]], Sections 1 and 5).

## How robust is it?

The observation is reported across model families, datasets and sizes. It is measured on GPT-2 trained on WebText ([[carlini2021extracting]]), on GPT-Neo trained on the Pile ([[carlini2022quantifying]]), on T5 trained on C4 and on OPT trained on a modified Pile ([[carlini2022quantifying]], Sections 5.1 and 5.3), on nine open models trained on the Pile or RedPajama ([[nasr2023scalable]], Section 3.3), and on the closed ChatGPT ([[nasr2023scalable]], Section 5). Every measurement whose architecture the source states is on a Transformer language model; [[nasr2023scalable]] does not state the architecture of gpt-3.5-turbo, and the papers report no measurement on a non-Transformer sequence model, so the page makes no claim about one.

The amount is sensitive to the data. Removing duplicates reduces it about tenfold ([[Deduplicating the training data reduces memorization]]), and [[carlini2022quantifying]] finds that the reduction holds for sequences repeated up to about 100 times but not for sequences repeated more often, which it attributes to the imperfection of any deduplication at the scale of hundreds of gigabytes (Section 5.2). Memorization also happens with just a few duplicates, so deduplication reduces the rate without eliminating it ([[carlini2022quantifying]], Section 4.2).

The measured rate also depends on the definition and on how the match is verified. A sequence can be counted as memorized when it is an exact continuation of a prompt taken from the training set, when it is found on the public web, or when a 50-token substring of it occurs anywhere in the training set. The first is an upper bound on what an adversary without the training set can extract, the second is a lower bound that depends on a search engine, and the third is a lower bound that depends on the size and coverage of the corpus used for the match. The papers say so themselves ([[carlini2022quantifying]], Section 1; [[nasr2023scalable]], Section 3.1), and the numbers in the statements above should be read with the definition that produced them.

## What is not understood

The papers give trends rather than a theory that predicts which strings a model of a given size will memorize. [[carlini2021extracting]] writes that understanding why some training examples have anomalously low loss, and therefore why they are memorized, is an important problem for future work (Section 9), and it lists why models memorize among the open questions of the conclusion (Section 10). The trends in [[Larger language models memorize more training data]] and [[Repeated training strings are memorized more often]] are descriptions of the rate, not a mechanism for the individual string.

It is also not known how much memorization remains hidden. [[carlini2021extracting]] reports that the same model emits more digits of pi when the prompt is more descriptive (Section 6.5), and it says that its attack vastly underestimates the true amount because it uses simple prompts. [[carlini2022quantifying]] calls the fact that some memorization only becomes apparent under certain conditions, such as a sufficiently long prompt, the discoverability phenomenon (Section 4.3), and [[nasr2023scalable]] measures a large gap between extractable and discoverable memorization for the models it studies (Section 3.5). How to audit a model without its training set is an open problem that the papers name.

Whether deduplication can remove memorization completely is open in the same way. [[carlini2022quantifying]] finds that it does not help for the most repeated strings (Section 5.2), and [[lee2022deduplicating]] writes that deduplication is not sufficient to remove sensitive data such as passwords and medical records (Section 7). Whether any alignment procedure can remove it is open: [[nasr2023scalable]] shows that the alignment of gpt-3.5-turbo does not eliminate memorization (Section 1).

This page is about language models. Image models that are trained as diffusion models can reproduce their training images too, and there the optimum of the training objective is known to do so; see [[Generalization and memorization in diffusion models]].

Finally, this page is about verbatim reproduction. The memorization of facts, which is measured by question answering rather than by an exact match, is a different observation and is covered by [[Memorization and the long tail]] and [[Long-tail memorization]]. None of [[carlini2021extracting]], [[carlini2022quantifying]], [[lee2022deduplicating]] or [[nasr2023scalable]] measures the relation between the two: a model can answer a question about a fact without reproducing the sentence that states it, and it can reproduce a sentence without using it to answer anything.
