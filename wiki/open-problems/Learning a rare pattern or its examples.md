---
type: open-problem
summary: "At what number of distinct examples does a language model start generalizing a rare pattern to new combinations of familiar tokens?"
home: "[[Open problems]]"
prerequisites: ["[[Memorization and the long tail]]", "[[Compositional generalization]]"]
status: open
review: draft
---

> [!open]
> At how many distinct examples of a rare pattern over familiar tokens does a language model stop reproducing the training examples and start generalizing the pattern to new combinations of the same tokens?

## The question

No source states this question as a conjecture, so there is no conjecture note to embed. The question is the one planned under "Memorization and the long tail" in [[Open problems]]. What the sources give are measurements on either side of it: how repetition of the same training strings changes verbatim memorization, how the number or diversity of distinct examples changes generalization in particular tasks, how balancing a rare pattern in synthetic arithmetic changes accuracy, and how the familiarity of tokens changes in-context compositional generalization. No source measures a threshold in the number of distinct examples of one rare pattern while holding the other factors fixed.

Stated in words, the question fixes neither the pattern, the model's training procedure nor the measure of success. A precise statement would have to fix at least the following, and no source fixes all of them together:

1. **The pattern and its tokens.** A rare pattern is a regularity over tokens that the model already knows from its training data: familiar words, digits, or other tokens that occur often enough that no individual token is novel. What counts as familiar is relative to a pretraining corpus or training distribution. The boundary is shown by [[an2023examples]], where replacing target-side words with random-character fictional words lowers in-context compositional accuracy, but no source defines a threshold of token familiarity. The pattern itself could be a syntactic construction, an arithmetic rule such as a carry chain, or another rule over combinations of tokens; a statement must name which class of patterns it is about.
2. **What makes examples distinct.** An example is a token sequence that instantiates the pattern. Distinct examples differ in their token combinations; repeating one example many times produces many exposures but only one distinct example. A rare pattern is one with few distinct instantiations in the training data, relative to other patterns or relative to the size of the data. The question asks for the number of distinct examples, not the number of repetitions, the total number of training tokens, or the number of optimization steps; the sources below measure each of these separately, and a statement that does not separate them cannot answer the question.
3. **Where the examples are seen.** The same word "example" is used for training examples that change the weights — in pretraining from scratch or in fine-tuning — and for in-context demonstrations that do not change the weights. A model's prior from pretraining, the number of optimization steps, and the model's size also enter, and the sources examine these in different regimes. An answer in one regime does not by itself answer the question in another.
4. **The success criterion.** Generalizing the pattern means succeeding on new combinations of the familiar tokens that satisfy the pattern but were not among the training examples. The criterion has to distinguish that success from reproducing training examples or from succeeding on in-distribution examples of the same kind, and it has to name the baseline or chance level and whether "start generalizing" means crossing a fixed accuracy or leaving a memorization-only baseline.

## What is known

No result measures the number of distinct examples at which a language model starts generalizing a rare pattern over familiar tokens. The known results divide into four groups, each fixing some of the distinctions above and leaving others open.

**Repetition produces memorization rather than distinct instances.** The first group measures what happens when the same string or subset occurs many times in the training data. These results show that repeating a training string more often increases verbatim recall and that repeating a small subset can damage held-out performance; they do not add new combinations of the same tokens.

![[Repeated training strings are memorized more often]]

![[Repeating a small fraction of the data many times degrades performance]]

![[Deduplicating the training data reduces memorization]]

The theory of [[Memorization and the long tail]] gives one reason a learner may keep rare training examples rather than abstracting a pattern from them: on long-tailed data, fitting the examples in the tail is necessary for low excess error. That theory is about the labels of rare subpopulations rather than about recombining their tokens into a new pattern, and it does not say when a model that fits rare examples would generalize a pattern to new combinations.

**Distinct examples and diversity affect generalization.** The second group varies how many distinct examples are available or whether examples are unique, and measures a change in generalization time, in-context gain or fine-tuning behaviour. The settings differ — a synthetic algorithmic task, in-context demonstrations on translation, and fine-tuning of an instruction-following model.

![[Learning time to generalise grows as the training data shrinks]]

![[The gain of many-shot in-context learning comes from distinct demonstrations]]

![[Fine-tuning on fewer unique insecure code examples produces less misalignment]]

**Rare patterns in structured tasks over familiar tokens.** Decimal addition gives a setting in which the rare pattern is identified explicitly: the digits are familiar tokens, a carry chain is a pattern over them, and long carry chains are rare under uniform random sampling. Balancing the number of carry-ons or reversing the output format changes whether a small transformer learns the task and generalizes to longer or harder instances.

![[Reversing the output digits makes small-transformer addition local and sample-efficient]]

![[Balancing the carry-on counts in the training data improves three-digit addition accuracy]]

![[Addition failures concentrate on sums with long carry chains]]

![[Balanced carry sampling makes forward decimal addition length-generalize]]

**Familiar tokens, example selection and rare triggers or concepts.** The last group bears on the familiar-token side of the question and on frequency effects. With pretrained language models and in-context demonstrations, the structural similarity and coverage of demonstrations affect held-out compositional accuracy, and replacing familiar words with fictional ones lowers it. In a small synthetic transformer, the number and frequency of trigger tokens changes how fast the induction head is learned. In multimodal pretraining, zero-shot performance on a concept grows log-linearly with the concept's frequency across 16 plots, with a slight dip at high-frequency concepts in some plots ([[udandarao2024zero]]); on this page's reading, concepts are not patterns over familiar tokens and frequency is not a count of distinct examples.

![[Structural similarity of in-context examples brings large gains on held-out semantic parses]]

![[In-context compositional generalization is much weaker on fictional words than on commonly used words]]

![[The number and frequency of triggers changes how fast the induction head is learned]]

![[Performance on a concept grows log-linearly with its frequency in the pretraining data]]

## What a solution would have to show

No source states the question precisely enough to be settled, so nothing below is a claim of a source; it is what the results above leave for a statement to establish. A solution would have to give one of the following for a named class of patterns, a named token distribution and a named model and training procedure:

1. **A controlled measurement separating distinctness from repetition.** An experiment that varies the number of distinct examples of one rare pattern over familiar tokens while holding the total number of training tokens or optimization steps and the repetition count fixed, and evaluates held-out combinations of those same tokens against a stated baseline. The existing repetition measurements vary copies of the same string and read out verbatim memorization; the arithmetic results vary the support of carry patterns and the total training-set size within one synthetic task; the in-context result varies the selection of a fixed number of demonstrations. A measurement of the threshold has to vary the number of distinct examples and hold the other factors apart.
2. **A threshold, a sample-complexity bound, or a proof that no threshold exists.** A statement of the form: for this pattern class and model, below some number of distinct examples held-out accuracy stays at the baseline (or drops with memorization), and above it generalization occurs; or a sample-complexity bound for learning the pattern from distinct examples; or a proof that no finite threshold separates memorization from generalization for a named pattern class. The closest existing curves are not this statement: [[Learning time to generalise grows as the training data shrinks]] measures the time to generalize as the fraction of a fixed task's data changes, [[Balancing the carry-on counts in the training data improves three-digit addition accuracy]] changes the distribution of carry-on counts at a fixed training-set size, [[Reversing the output digits makes small-transformer addition local and sample-efficient]] reports a phase transition as the total number of addition samples grows, and [[Performance on a concept grows log-linearly with its frequency in the pretraining data]] reports a gradual log-linear frequency trend in a multimodal setting. A solution must also say whether the transition is sharp or gradual.
3. **An account of the role of token familiarity and pattern coverage.** An explanation or measurement of how generalization of a rare pattern depends on how familiar its tokens are and on which combinations of them the examples cover, connecting the unfamiliar-word gap of [[In-context compositional generalization is much weaker on fictional words than on commonly used words]], the example-selection effects of [[Structural similarity of in-context examples brings large gains on held-out semantic parses]], and the carry-pattern effects of [[Balanced carry sampling makes forward decimal addition length-generalize]]. None of these sources measures the number of distinct examples of one pattern while varying token familiarity or coverage systematically.
4. **A separation of memorization from pattern generalization.** A measurement that records both verbatim recall of the rare training examples and accuracy on new combinations of the same familiar tokens as the number of distinct examples grows, so that "start generalizing" can be located rather than inferred from held-out accuracy alone. The memorization results track extraction of training strings; the compositional studies track held-out combinations; no source follows both through the transition for one rare pattern.

Each of these must name the pattern class, the token distribution, the training regime and the success criterion.

## Approaches tried

- **Extraction and duplication measurements** ([[carlini2021extracting]]; [[carlini2022quantifying]]; [[lee2022deduplicating]]). These opened the question by measuring how often training strings are reproduced as a function of how many times they occur and of model size, and by showing that deduplication reduces reproduction. They went as far as log-linear trends in verbatim extraction with repetition count and model size, and stopped at memorization of whole strings: they do not measure generalization of a pattern to new combinations of familiar tokens, nor a count of distinct examples at which that begins.
- **Repeated-subset pretraining** ([[hernandez2022scaling]]). Trains language models on mostly unique data with a small repeated fraction and varies the repeat count and subset size over orders of magnitude. It went as far as a double-descent curve in repeat frequency and a power-law boundary in model size, with the worst degradation where the repeated subset is memorized; it stopped at damage to held-out loss from repetition, not at the number of distinct examples needed to learn a pattern.
- **Training-fraction and grokking studies** ([[power2022grokking]]). Varies the fraction of equations used for training on small binary-operation tasks and measures when validation accuracy reaches generalization. It went as far as showing that the time to generalize rises sharply as the training fraction shrinks while final accuracy stays high in the range tried; it stopped at small synthetic tasks with unrelated symbol tokens, reports a time-to-generalization effect rather than a threshold in distinct examples, and gives no mechanism for a rare natural-language pattern over familiar tokens.
- **Balanced sampling and data formats for arithmetic** ([[lee2023teaching]]; [[zhou2023what]]; [[jelassi2023length]]). These studies make the carry pattern explicit, showing that long carry chains are where failures concentrate and that balancing carry-on counts or reversing the output order changes accuracy and length generalization. They went as far as sample-efficient learning and length generalization on small decimal-addition transformers; they stopped at synthetic arithmetic with fixed digit formats and small models, and varied training-set size or support of carry patterns rather than the number of distinct examples of a rare pattern in a language model.
- **In-context example selection and token familiarity** ([[an2023examples]]). Converts COGS into an in-context semantic-parsing suite, enforces coverage of primitives, measures the effect of structural similarity, diversity and complexity of demonstrations, and compares familiar words with random-character fictional words. It went as far as large gains from structurally similar examples and a large gap between familiar and fictional words; it stopped at a fixed number of in-context examples selected from one synthetic suite with pretrained API models, with no weight training, no count of distinct examples as a variable, and no rare pattern over familiar tokens isolated from grammar coverage.
- **Rare triggers and class frequency** ([[bietti2023birth]]; [[udandarao2024zero]]). One line varies the number and frequency of trigger tokens in a small bigram transformer and observes slower induction-head learning for fewer or rarer triggers; the other measures zero-shot performance against concept frequency across multimodal pretraining datasets and finds a log-linear relationship. Both reached frequency effects on learning or performance, and both stopped short of a threshold in distinct examples for a rare pattern over familiar tokens: the first is a simplified synthetic language model built to study global bigrams alongside the induction-head mechanism, and the second concerns concepts and images rather than compositional patterns over familiar tokens.
- **Distinct demonstrations and fine-tuning diversity** ([[agarwal2024manyshot]]; [[betley2025emergent]]). These approaches vary whether examples are distinct or repeated: many-shot in-context learning repeats a small demonstration set against using new demonstrations, and fine-tuning experiments compare subsets of unique examples against the full set at fixed training steps. They went as far as showing that distinct examples matter more than longer prompts or repeated exposures in their settings; they stopped at long-context translation prompts and general misalignment after fine-tuning, not at generalizing a rare pattern to new combinations of familiar tokens, and neither reports a threshold count.
