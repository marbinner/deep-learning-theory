---
type: definition
kind: object
family: benchmark
summary: "A suite of compilers and an evaluation framework that translate the unit-test-driven Python code generation benchmarks HumanEval and MBPP into 18 more programming languages, giving parallel multilingual benchmarks in 19 languages."
source: "[[cassano2022multipl]]"
locator: "Abstract, Section I, Sections III-A and III-B, and Appendix B-B"
measures: "The functional correctness of code generated from a natural-language problem description in each of 19 programming languages: whether a generated function passes the hidden unit tests of the problem in that language."
domain: code
metric: "pass@$k$: with $N \\geq k$ completions sampled per problem and $c$ of them passing all the hidden unit tests, the unbiased estimator $1 - \\binom{N-c}{k}/\\binom{N}{k}$; the paper takes 200 completions at each temperature, temperature 0.2 for pass@1 and temperature 0.8 for pass@10 and pass@100."
items: 3059
review: draft
---

**MultiPL-E** is a suite of compilers and an evaluation framework for translating unit-test-driven code generation benchmarks from Python into other programming languages, used in the paper to build the first massively multilingual code generation benchmark ([[cassano2022multipl]], Abstract and Section I). Each of its 18 small compilers translates four components of a problem from Python into a target language — the function signature, the unit tests, the comment describing the expected behaviour, and the type annotations where the target is statically typed — without translating the body of the function, which is what the code generation model must synthesise; a rule-based tool also translates Python-specific terminology in the comments ([[cassano2022multipl]], Section I). Applied to [[HumanEval]] and [[MBPP]], it gives two parallel benchmarks, MultiPL-HumanEval and MultiPL-MBPP, over 19 languages spanning scripting, systems, typed and untyped languages of different popularity: MultiPL-HumanEval has 3,059 instances, the modified set of 161 Python problems in each of the 19 languages, and MultiPL-MBPP has 7,619, the modified set of 401 problems in each of the 19 (Section I and Appendix B-B). A containerized sandbox compiles each sampled program, runs it under a timeout, validates its result against the unit tests and classifies the output, and a generated function is counted correct when it passes all tests ([[cassano2022multipl]], Section I and Section II-C). On these benchmarks the paper evaluates Codex, CodeGen and InCoder with pass@$k$: with $N \geq k$ completions sampled per problem and $c$ of them passing every test, the estimator is the unbiased one from the Codex report,
$$\operatorname{pass@}k := \mathbb{E}\left[1 - \frac{\binom{N-c}{k}}{\binom{N}{k}}\right],$$
with $N = 200$ completions at each temperature, temperature 0.2 for pass@1 and temperature 0.8 for pass@10 and pass@100 ([[cassano2022multipl]], Section IV-B). It finds that Codex performs similarly to its Python performance on several other languages, most notably JavaScript, and that performance is correlated with language popularity, though some niche languages perform as well as more popular ones ([[cassano2022multipl]], Section IX and Section I).

> [!notation]
> - $N$ — the number of samples drawn for one problem. The source writes `n`; the wiki's $n$ is the number of training examples.
> - $c$ — the number of those samples that pass the unit tests of the problem.

```quote
MultiPL-E: a suite of compilers and an evaluation framework for translating code generation benchmarks from Python into other programming languages. MultiPL-E translates unit tests, doctests, Python-specific terminology, and type annotations. [...] Two parallel benchmarks for code generation in 19 languages encompassing a variety of programming paradigms, language features, and popularity levels.
```

## Remarks

- The MBPP problems are modified before translation: their assertions are removed from the prompts and used as hidden unit tests, and a function signature is mechanically added to each prompt, inferred from the name and arity the assertions imply (Section III-A).
- Of the 164 original HumanEval problems, 3 are excluded because their prompts carry Python helper functions, 2 are modified to use unit tests instead of randomized testing, and up to 5 more fail to compile to certain typed languages because of untranslatable types such as `Any` (Section III-D).
- The benchmark counts instances, not problems: the same problem appears once per language, so MultiPL-HumanEval and MultiPL-MBPP hold 161 and 401 distinct problems each (Appendix B-B).
- MultiPL-E is a system and an approach, not a single dataset: the paper states that its approach is extensible to new models, benchmarks and languages, and lists other Python benchmarks it could translate, such as MathQA-Python and APPS (Section VIII).
