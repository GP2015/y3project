module switches (
    input wire enable,
    output wire [31:0] rdata,
    input wire [15:0] SW
);
    assign rdata = enable ? {16'b0, SW} : 32'b0;
endmodule
