program factorial;
	var num, facto:integer;
	function f(n:integer):integer;
		begin
			if n>0 then f:=f(n-1)*n else f:= 1;
			num := num*2
		end;
	begin
		read(num);
		facto:=f(num);
		write(facto, num/2)
	end
