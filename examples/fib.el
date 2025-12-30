program fibonacci;
var n, result: integer;

function fib(count): integer;
var a, b, temp, i: integer;
begin
    a := 0;
    b := 1;
    i := 1;
    while i < count do
    begin
        temp := a + b;
        a := b;
        b := temp;
        i := i + 1
    end;
    fib := b
end;

begin
    read(n);
    result := fib(n);
    write(result)
end.
