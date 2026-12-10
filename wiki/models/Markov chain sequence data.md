---
type: model
summary: "Sequences drawn from a Markov chain, a solvable model of how sequence models learn in-context statistics."
home: "[[Model systems]]"
prerequisites: ["[[In-context learning]]"]
frameworks: []
explains: ["[[In-context learning]]"]
review: draft
---

> [!claim]
> Each sequence of Markov chain sequence data comes from its own random transition matrix, so the next-token probabilities depend on the context alone, and a two-layer attention-only transformer learns them in three stages: uniform, then unigram counts, then the in-context bigram statistics.

**Markov chain sequence data** is a synthetic sequence-modelling task in which every training sequence is drawn from its own randomly drawn [[Markov chain sequence data (definition)|Markov chain]]. The model sees a prefix of tokens and predicts the next one, and because the chain changes from sequence to sequence, the prediction has to be read from the transitions in the current context rather than from statistics fixed over a corpus. It matters because this makes [[In-context learning|in-context learning]] an exactly defined statistical problem: the Bayes-optimal predictor is a smoothed count of the transitions seen in the prefix, up to a difference in the distribution of the first token that the source notes, and the paper measures how close a trained transformer is to that predictor and to a simpler one that ignores the order of the tokens ([[edelman2024evolution]], Sections 1 and 2.2). The source also calls the task in-context learning of Markov chains, or ICL-MC.

## Definition

![[Markov chain sequence data (definition)]]

The task has two natural predictors. One treats the tokens as independent draws and estimates the stationary distribution from their frequencies; the source calls it the unigram strategy. The other estimates each transition probability from the counts of transitions in the prefix; the source calls it the bigram strategy, and it is the predictor the trained models approach.

![[In-context bigram prediction (definition)]]

The unigram strategy is the simpler predictor and the bigram strategy is the one that uses the order of the tokens. The source measures a trained model against both with the KL divergence between its next-token distribution and each strategy, so that "which algorithm the model uses" becomes a number rather than an interpretation ([[edelman2024evolution]], Section 3.1).

## Why theory uses it

**The Bayes-optimal predictor is a smoothed count.** The transition matrix is drawn from a Dirichlet prior, so after a prefix the posterior distribution of each row is again a Dirichlet distribution, and its mean is the smoothed in-context frequency of the next token. The source gives the formula and the two baselines that follow from it ([[edelman2024evolution]], Section 2.2).

**A transformer can represent the solution.** The source constructs weights for a single-head, two-layer [[Transformers|attention-only transformer]] whose output approaches the in-context transition counts. The first layer looks one token back, and the second attends to earlier positions that followed the current token, which is the circuit the source calls a statistical induction head ([[edelman2024evolution]], Sections 1 and 2.3).

![[A two-layer attention-only transformer can compute in-context bigram statistics]]

The construction gives the empirical frequencies of the prefix; the bigram strategy of [[In-context bigram prediction (definition)]] adds one pseudo-count per state, and the two agree as the number of transitions grows.

**The data distribution can be varied.** The prior over chains is a dial: the source trains on distributions that interpolate between one where the unigram strategy is Bayes optimal and one where it is no better than uniform, so the usefulness of the unigram stage can be turned on and off while the original task is held fixed for evaluation ([[edelman2024evolution]], Section 3.1 and Appendix B).

## What it reproduces

**Learning in stages.** A two-layer attention-only transformer does not reach the bigram solution in one step. Its loss first drops to the level of the unigram strategy, stays on a long plateau, and then drops again when the bigram solution forms, with a corresponding switch in which baseline it resembles. The source reads the transition as a phase transition and connects it to the formation of [[Induction heads|induction heads]] in language models ([[edelman2024evolution]], Section 3.1).

![[Transformers learn in-context Markov chain statistics in stages]]

**A simple solution can delay the correct one.** The unigram stage is simpler, but the source's experiments do not show that it is a necessary step. Training on distributions with little or no unigram signal removes the long plateau and speeds up learning of the bigram solution, and the models are still evaluated on the original distribution ([[edelman2024evolution]], Section 3.1).

![[Removing the unigram signal speeds up learning of the bigram solution]]

The source's reading is that the unigram solution is a simpler predictor that the model fits first, and that its presence can delay the formation of the more complex bigram circuit ([[edelman2024evolution]], Section 1 and Section 3.1).

## What it leaves out

**The theory is a construction and a minimal model.** Proposition 2.2 gives weights that make the transformer compute the bigram statistics; it does not say that training finds them. The paper's optimization analysis is for a simplified minimal two-layer model, not for the transformer ([[edelman2024evolution]], Sections 2.3 and 3.2).

**The experiments are small.** The source trains two-layer attention-only transformers with hidden dimension $16$ on small chains, two or three states in most experiments, with sequences of length $100$ or $200$, and the paper does not claim that the phase structure or the mechanism extends to natural language ([[edelman2024evolution]], Appendix B and Section 4).

**One chain is drawn per sequence.** The source contrasts its task with one in which all sequences come from the same Markov chain and, after certain trigger tokens, the following token is chosen deterministically. There, successful prediction needs both global bigram statistics and in-context copying, whereas in this task the in-context statistics are necessary and sufficient ([[edelman2024evolution]], Section 1.1).

**Only bigrams are analysed in theory and in detail.** The paper extends the experiments to $3$-grams and reports the same hierarchical learning, but says that single-head models could not reach beyond the bigram level and leaves a more thorough investigation to future work ([[edelman2024evolution]], Section 3.3).