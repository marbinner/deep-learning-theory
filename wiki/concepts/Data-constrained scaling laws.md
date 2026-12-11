---
type: concept
summary: "How repeated epochs of limited data trade against parameters: a scaling law in which repeated tokens and excess parameters are worth less than fresh ones."
home: "[[Scale and emergence]]"
prerequisites: ["[[Neural scaling laws]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> When the supply of unique text runs out, the loss of a language model keeps falling: a few epochs over the same corpus cost almost nothing, and beyond that both repeated tokens and parameters beyond what the data can support are worth progressively less, so additional compute goes further into more epochs than into a larger model.

**Data-constrained scaling laws** describe how the loss of a language model falls when the compute budget grows but the corpus does not. The laws of [[kaplan2020scaling]] and [[hoffmann2022training]] assume that the data can grow with the model, and they are fitted to runs that see each token once. [[muennighoff2023scaling]] asks what happens when that stops being possible: it trains more than 400 transformer language models, from 10 million to 9 billion parameters and up to 1500 epochs, and fits an extension of the Chinchilla law in which the number of tokens and the number of parameters are replaced by *effective* counts that saturate. The practical content is a rule for allocation and a rule for return. A few epochs are nearly free, so a corpus can be stretched; the model that a fixed compute budget should buy becomes smaller and is trained longer; and the return on repetition decays to zero, so collecting data still matters.

The question is not academic. [[muennighoff2023scaling]] cites an estimate that high-quality English text would be exhausted by 2024 under the Chinchilla allocation, and notes that for most languages the available text is already several orders of magnitude short of it. What to do at that point — repeat, spend the budget on parameters anyway, or find other data — is what the law is for.

## Intuition

The argument of [[muennighoff2023scaling]] (Section 3.1 and Appendix A) is that a token seen a second time teaches less than a fresh one. The model has already learned part of the information the token carries. If each pass over a token is worth a fixed fraction of the pass before it, then the total value of any number of passes is a geometric series, and a geometric series converges: no amount of repetition is worth more than a finite number of fresh tokens. That finite number is the effective data size, and it is what the data term of the scaling law should count.

The same paper applies the argument to parameters, from the other side. A model with a billion parameters trained on a million tokens has a billion parameters but only a million tokens of signal, and the parameters beyond the count that the data can support learn the same features over again. So the effective parameter count saturates as the model is enlarged beyond the compute-optimal size for its data. The illustration in [[muennighoff2023scaling]] is the extreme case: a model trained on a single token gains nothing from parameters beyond the first few.

Which of the two saturates first decides how to spend the next unit of compute. If parameters lose their value faster than tokens, then once the model is at the compute-optimal size for its data, the next unit of compute is better spent on another epoch than on another parameter. That is what the fitted half-lives of [[muennighoff2023scaling]] say, and it departs from the prescription of [[hoffmann2022training]] to grow both in equal proportion: both still grow, with epochs scaled faster.

## The smallest model that shows it

[[muennighoff2023scaling]] derives the form for a corpus of $U$ unique tokens passed over for $E$ epochs (Appendix A). Each pass is worth a fixed fraction of the pass before it, so the value of the passes is a geometric sum; the sum converges, and its limit is a fixed multiple of the corpus. Written in terms of the number of repetitions, the sum becomes the effective data size below, with one constant: the half-life, the number of repetitions at which another pass is worth about a third of a fresh one. The paper works through the arithmetic on the smallest case, a single token passed over five times, only to show that the exponential form is a good approximation of the exact geometric sum.

![[Effective data size]]

The step from the single token to a language model is the step from the effective count to the fitted law: the effective data size replaces the number of tokens in the data term of the law of [[hoffmann2022training]], and the effective parameter count replaces the number of parameters in its parameter term.

![[Effective parameter count]]

What the model does not show is why the fraction retained per pass should be the same at every scale, or why the half-life should be a constant rather than a function of the model size, the corpus or the number of epochs already run. Those are the fitted parts. [[muennighoff2023scaling]] fits one half-life for the data and one for the parameters, over models from 7 million to 9 billion parameters, and finds that the fit is stable (Appendix A).

## Formal statement

The fitted law puts the two effective counts into the form of [[hoffmann2022training]].

![[Data-constrained scaling law]]

With one epoch and no excess parameters the two effective counts are the counts themselves, and the law is the Chinchilla law exactly; the two differ only when the data is repeated or the model is larger than its data supports. Over the 182 runs the extended form fits considerably better than the Chinchilla form applied unchanged, which is the evidence that [[muennighoff2023scaling]] draws for the two decay terms.

The order of the two half-lives is the substantive consequence that [[muennighoff2023scaling]] draws.

![[Excess parameters lose value faster than repeated data]]

The argument that [[muennighoff2023scaling]] gives for the order is in Appendix A.1. As compute grows from the one-epoch optimum, the parameter count and the number of tokens initially grow in proportion, as the Chinchilla law says. The parameter count reaches its half-life first, because its half-life is the shorter one; from that point on, a parameter added at the same computational cost as a token is worth less than the token, and the optimal allocation departs from proportionality. The frontier bends towards epochs rather than parameters.

## Evidence and limits

The first empirical claim, from [[muennighoff2023scaling]], is that a few epochs cost little.

![[Four epochs of repeated data cost little]]

The second is that repetition is not free. [[hernandez2022scaling]] repeats a small fraction of the data rather than the whole corpus, and finds a double descent in the number of repeats rather than a plateau.

![[Repeating a small fraction of the data many times degrades performance]]

The two findings are about different setups: [[muennighoff2023scaling]] repeats the entire available corpus, while [[hernandez2022scaling]] holds 90 per cent of the tokens unique and repeats a subset. [[muennighoff2023scaling]] says that repeating a fraction may need an additional parameter for the size of the fraction and for when in training the repetition happens, and leaves the question to future work (Appendix Q). The page therefore does not set the one finding against the other. The limits of the law are those of its fit.

- **One dataset, one architecture, one tokenizer.** The coefficients are fitted on C4 with the GPT-2 architecture and tokenizer, and the exponents are taken from the C4 fit of [[hoffmann2022training]]. [[muennighoff2023scaling]] notes that the precise ratios vary considerably across datasets (Appendix B).
- **A form that cannot rise.** The law assumes that excess parameters and excess epochs only plateau the loss. [[muennighoff2023scaling]] reports that in its own runs excess parameters do raise the loss, attributes this to hyperparameters and the absence of explicit regularization, and removes the outliers where it happens from the fit, though it says it cannot identify every such run (Section 5 and Appendix F). It also reports epoch-wise double descent in the same body of runs, where the loss rises around 200 epochs and then falls again (Appendix D).
- **Failing runs.** [[muennighoff2023scaling]] reports that the law underestimates the final loss of models whose loss rises midway through training, such as those trained for 44 epochs (Section 6).
- **Extrapolation.** The fit spans models from 7 million to 9 billion parameters and 1 to 500 epochs, and the whole body of runs reaches 8.7 billion parameters and 900 billion tokens; the frontier beyond them is the fitted form extrapolated, not a measurement (Section 6).

[[muennighoff2023scaling]] also measures two ways of finding more data. Mixing Python code into the corpus at up to half of the tokens gives an effective doubling of the tokens on natural-language tasks. Of the two filtering steps the paper tests, perplexity filtering is effective and deduplication does not improve downstream performance on C4, while on a noisier corpus filtering is more effective still (Section 7). Both are alternatives to repetition, not part of the law.

## Relation to other ideas

- [[Neural scaling laws]] is the phenomenon that the data-constrained law extends: a power law in the sizes, here in the effective sizes. The extension leaves the form and changes what is counted.
- [[Compute-optimal allocation scales parameters and data equally]] is the law that the data-constrained law generalizes. It is the case of one epoch and no excess parameters, and the two coincide there; the difference appears when the data is repeated or the model has more parameters than its data supports.
- [[Double descent]] appears in the same experiments as a function of the number of epochs, in both [[muennighoff2023scaling]] and [[hernandez2022scaling]]: the first removes most of the runs that show it from its fit, and the second makes it the finding.
- [[Overparameterization]] is the regime in which the model has far more parameters than samples; the effective parameter count is how the fitted law prices the parameters beyond what the data can support.
- [[Data pruning and scaling laws]] takes the other route to the same problem, getting more from a fixed corpus by choosing which tokens to keep rather than by repeating them.

What is open is whether the two half-lives are properties of language modelling or of this corpus and tokenizer; whether they change with scale, since the fit spans three orders of magnitude in parameters and the law is extrapolated beyond it; and why repeated tokens and excess parameters decay at all. The fitted form describes the decay, and [[muennighoff2023scaling]] derives its shape from a geometric argument, but the argument does not explain why the fraction retained per pass should be the same at every scale; the paper says that the returns from additional epochs may depend heavily on hyperparameters such as the learning rate, dropout and the optimizer, which it fixes at commonly used values (Appendix Q).
