program chicken_rabbit;
const total = 35;
var heads, feet, chicken, rabbit: integer;
begin
    heads := total;
    feet := 94;
    { 鸡兔同笼问题 }
    rabbit := (feet - 2 * heads) / 2;
    chicken := heads - rabbit;
    write(chicken);
    write(rabbit)
end.
