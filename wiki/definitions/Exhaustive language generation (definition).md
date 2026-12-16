---
type: definition
kind: property
summary: "Generation in the limit with a generate-only mode whose strings, together with those already generated or seen, eventually cover the target language."
source: "[[charikar2024exploring]]"
locator: "Definition 5"
review: draft
---

In the [[Language generation in the limit (definition)|language generation in the limit]] task, let a generating algorithm output at step $t$ a generator $\mathcal{G}_t$ that maps positive integers to strings of $\mathcal{U}$; the string output at step $t$ is $\mathcal{G}_t(1)$. Write $Z_{<t}$ for the set of distinct strings among $\mathcal{G}_1(1),\dots,\mathcal{G}_{t-1}(1)$, and $Z_{\ge t}$ for the set of distinct strings in the infinite sequence $\mathcal{G}_t(1),\mathcal{G}_t(2),\dots$ that the algorithm would generate if the input stopped at step $t$.

The algorithm **exhaustively generates in the limit** from a language collection $\mathcal{C}$ if, for every target language $\mathcal{K}\in\mathcal{C}$ and every enumeration of $\mathcal{K}$, there is a finite $t^\star$ such that for every $t\ge t^\star$:

1. $\lvert Z_{\ge t}\setminus\mathcal{K}\rvert<\infty$: after switching to generate-only mode, the generator makes only finitely many mistakes; and
2. $\mathcal{S}_t\cup Z_{<t}\cup Z_{\ge t}\supseteq\mathcal{K}$: the strings already seen or generated and those generated from time $t$ onward cover the target language.

```quote
A generating algorithm $\mathcal{A}$ exhaustively generates in the limit from languages in a collection $\mathcal{C}$, if for any $K\in\mathcal{C}$ and any enumeration of $K$, there exists $t^{*}<\infty$ such that for any $t\geq t^{*}$, it holds that

- 1.

$|Z_{\geq t}\setminus K|<\infty$.

[...]

- 2.

$S_{t}\cup Z_{<t}\cup Z_{\geq t}\supseteq K$.
```

> [!notation]
> - $\mathcal{G}_t$ — the generator, a map from positive integers to strings, output by the algorithm at step $t$.
> - $Z_{<t}$ — the set of distinct strings generated through step $t-1$; $Z_{\ge t}$ is the set that the generator at step $t$ would produce in generate-only mode.

## Remarks

The definition differs from [[Language generation in the limit (definition)|generation in the limit]] in two ways: it asks the output generators to be able to continue without further input, and it requires eventual coverage of all of $\mathcal{K}$ rather than merely validity of each output. The target language's already seen strings $\mathcal{S}_t$ and earlier outputs $Z_{<t}$ count toward coverage, so the generator need not regenerate them.
