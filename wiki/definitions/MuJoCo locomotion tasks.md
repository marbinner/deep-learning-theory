---
type: definition
kind: object
family: environment
summary: "The continuous-control robot locomotion tasks simulated in MuJoCo — Swimmer, Hopper, Walker, Half-Cheetah, Ant and the simple and full humanoids — released with the rllab benchmark suite."
axis: data
source: "[[duan2016benchmarking]]"
locator: "Section 2; Section 3; Section 3.2; Section 1.2 of the supplementary material"
action-space: continuous
observation: state
multi-agent: false
reward: dense
review: draft
---

**The MuJoCo locomotion tasks** are the locomotion category of the continuous-control benchmark suite of [[duan2016benchmarking]]: Swimmer, Hopper, Walker, Half-Cheetah, Ant, Simple Humanoid and Full Humanoid, simulated with the MuJoCo physics engine. Each task is a finite-horizon discounted Markov decision process with a set of states $\mathcal{S}$, a set of actions $\mathcal{A}$, a state $s$ that includes the joint angles, the joint velocities and the coordinates of the centre of mass and, in some tasks, the constraint forces (Hopper), the contact forces (Ant, Simple Humanoid and Full Humanoid) and, in Ant, the rotation matrix of the body, an action $a$ that is a vector of continuous controls, and a reward $r(s,a) = v_x - c \lVert a \rVert_2^2$, where $v_x$ is the forward velocity of the body and $c$ the coefficient of a quadratic penalty on the action, with further terms in some tasks: a constant bonus, a penalty for contact and a penalty for deviation from the forward direction. The goal in every task is to move forward as quickly as possible; an episode ends under a task-specific condition on the height of the body and, in Hopper and Walker, on its forward pitch, and Swimmer and Half-Cheetah have no termination condition.

```quote
Tasks with more complicated dynamics, such as locomotion, are implemented using MuJoCo (Todorov et al., 2012), a 3D physics simulator with better modeling of contacts. [...] In this category, we implement six locomotion tasks of varying dynamics and difficulty: Swimmer (Purcell, 1977; Coulom, 2002; Levine & Koltun, 2013; Schulman et al., 2015a), Hopper (Murthy & Raibert, 1984; Erez et al., 2011; Levine & Koltun, 2013; Schulman et al., 2015a), Walker (Raibert & Hodgins, 1991; Erez et al., 2011; Levine & Koltun, 2013; Schulman et al., 2015a), Half-Cheetah (Wawrzyński, 2007; Heess et al., 2015b), Ant (Schulman et al., 2015b), Simple Humanoid (Tassa et al., 2012; Schulman et al., 2015b), and Full Humanoid (Tassa et al., 2012). The goal for all the tasks is to move forward as quickly as possible.
```

> [!notation]
> - $\mathcal{S}$ — the set of states of a task.
> - $\mathcal{A}$ — the set of actions of a task.
> - $s$ — the state of the simulated robot.
> - $a$ — the action, a vector of continuous controls.
> - $r$ — the reward function, $r(s,a)$.
> - $v_x$ — the forward velocity of the body.
> - $c$ — the coefficient of the penalty on the action, in one task.

## Remarks

- The paper says "six locomotion tasks" and then names seven: Swimmer, Hopper, Walker, Half-Cheetah, Ant, Simple Humanoid and Full Humanoid, and Figure 1 illustrates seven (Section 3.2, Figure 1).
- Section 1.2 of the supplementary material gives each task's observation, reward and termination condition. Swimmer has a 13-dimensional observation and 2 actuated joints, Hopper 20 and 3, Walker 21 and 6, Half-Cheetah 20 and 6, Ant 125 and 8, Simple Humanoid 102 and 10, and Full Humanoid 142 and 28 with the reward and termination condition of Simple Humanoid. The paper gives no dimension of the action space and refers to the benchmark source code for the complete specification of the physics parameters (Section 1 of the supplementary material).
- A reward is given at every time step, so the entry gives `reward: dense`: the forward velocity less a penalty on the action, plus a constant bonus of $+1$ in Hopper, $+0.05$ in Ant and $+0.2$ in Simple Humanoid, a contact penalty in Ant and Simple Humanoid, and a penalty for deviation from the forward direction in Simple Humanoid; Full Humanoid has the reward of Simple Humanoid (Section 1.2).
- The tasks are single-agent: the paper defines the Markov decision process of one agent, with one state set and one action set, and a policy that maps a state to an action or to a distribution over actions (Section 2). It gives no second agent, so `multi-agent: false`.
- The observation is a vector of state features — joint angles, joint velocities, coordinates of the centre of mass, and in some tasks contact forces and the rotation matrix — and not an image, hence `observation: state` (Section 1.2).
- The benchmark and reference implementations are released at https://github.com/rllab/rllab (Abstract).