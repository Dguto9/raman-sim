The heat equation:
$
  (partial u)/(partial t) = alpha laplace u\
  (partial u)/(partial t) = alpha (partial^2 u)/(partial x^2) + alpha (partial^2 u)/(partial y^2)\
$
Discretized, this yields
$
    (u_(k+1,x,y) - u_(k,x,y))/(Delta t) = alpha (u_(k,x+1,y) - 2u_(k,x,y) + u_(k,x-1,y))/(Delta x^2) + alpha (u_(k,x,y+1) - 2u_(k,x,y) + u_(k,x,y-1))/(Delta y^2)\
$
for an explicit solution. By using the backward finite diffence we obtain an implicit solution:
$
    (u_(k+1,x,y) - u_(k,x,y))/(Delta t) = alpha (u_(k+1,x+1,y) - 2u_(k+1,x,y) + u_(k+1,x-1,y))/(Delta x^2) + alpha (u_(k+1,x,y+1) - 2u_(k+1,x,y) + u_(k+1,x,y-1))/(Delta y^2)\
$
Each can be simplified, assuming a square grid, so $Delta x = Delta y$:
- Explicit:
    $
        (u_(k+1,x,y) - u_(k,x,y))/(Delta t) = alpha/(Delta x^2) (u_(k,x+1,y) + u_(k,x-1,y) + u_(k,x,y+1) + u_(k,x,y-1) - 4u_(k,x,y))\
    $
- Implicit:
    $
        (u_(k+1,x,y) - u_(k,x,y))/(Delta t) = alpha/(Delta x^2) (u_(k+1,x+1,y) + u_(k+1,x-1,y) + u_(k+1,x,y+1) + u_(k+1,x,y-1) - 4u_(k+1,x,y))\
    $
A Crank-Nicolson method averages these two methods:
$
    (u_(k+1,x,y) - u_(k,x,y))/(Delta t) =\ 1/2 (alpha/(Delta x^2) (u_(k,x+1,y) + u_(k,x-1,y) + u_(k,x,y+1) + u_(k,x,y-1) - 4u_(k,x,y))\ + alpha/(Delta x^2) (u_(k+1,x+1,y) + u_(k+1,x-1,y) + u_(k+1,x,y+1) + u_(k+1,x,y-1) - 4u_(k+1,x,y)))\
$
Simplify further:
$
    (u_(k+1,x,y) - u_(k,x,y))/(Delta t) =\ alpha/(2 Delta x^2) (u_(k,x+1,y) + u_(k,x-1,y) + u_(k,x,y+1) + u_(k,x,y-1) - 4u_(k,x,y) +u_(k+1,x+1,y) + u_(k+1,x-1,y) + u_(k+1,x,y+1) + u_(k+1,x,y-1) - 4u_(k+1,x,y))\
$
Solve for $u_(k+1,x,y)$:
$
    u_(k+1,x,y) = u_(k,x,y) + (alpha Delta t)/(2 Delta x^2) (\ u_(k,x+1,y) + u_(k,x-1,y) + u_(k,x,y+1) + u_(k,x,y-1) - 4u_(k,x,y) +u_(k+1,x+1,y) + u_(k+1,x-1,y) + u_(k+1,x,y+1) + u_(k+1,x,y-1) - 4u_(k+1,x,y)\ )
$


To include a time-varying heat source $S(t,x,y)$
