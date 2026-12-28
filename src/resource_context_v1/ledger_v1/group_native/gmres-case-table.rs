// Independent public CSC exact A*x and allocation envelope.
const CASES:&[Case]=&[
Case{name:"identity2",n:2,m:2,ptr:&[0,1,2],rows:&[0,1],vals:&[2.0,2.0],rhs:&[2.0,-2.0],x:&[1.0,-1.0],len:[2,23],req:[16,184],floor:56},
Case{name:"indefinite3",n:3,m:3,ptr:&[0,1,2,3],rows:&[0,1,2],vals:&[2.0,-3.0,4.0],rhs:&[2.0,-6.0,-12.0],x:&[1.0,2.0,-3.0],len:[3,40],req:[24,320],floor:88},
Case{name:"nonsym3",n:3,m:3,ptr:&[0,2,5,7],rows:&[0,1,0,1,2,1,2],vals:&[4.0,-2.0,1.0,3.0,-1.0,1.0,2.0],rhs:&[2.0,-5.0,8.0],x:&[1.0,-2.0,3.0],len:[3,40],req:[24,320],floor:120},
Case{name:"restart2_band3",n:3,m:2,ptr:&[0,2,5,7],rows:&[0,1,0,1,2,1,2],vals:&[4.0,-2.0,1.0,3.0,-1.0,1.0,2.0],rhs:&[2.0,-5.0,8.0],x:&[1.0,-2.0,3.0],len:[3,27],req:[24,216],floor:107},
Case{name:"single",n:1,m:1,ptr:&[0,1],rows:&[0],vals:&[2.0],rhs:&[8.0],x:&[4.0],len:[1,10],req:[8,80],floor:28},
Case{name:"zero_rhs",n:3,m:3,ptr:&[0,2,5,7],rows:&[0,1,0,1,2,1,2],vals:&[4.0,-2.0,1.0,3.0,-1.0,1.0,2.0],rhs:&[0.0,0.0,0.0],x:&[0.0,0.0,0.0],len:[3,40],req:[24,320],floor:120},
];
