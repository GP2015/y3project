module ram (
    input wire clk,
    input wire enable,
    input wire [14:0] addr,
    input wire [31:0] wdata,
    input wire [3:0] wstrb,
    output wire [31:0] rdata
);
    reg [31:0] mem[32768];

    always @(posedge clk) begin
        if (enable) begin
            if (wstrb[0]) mem[addr][7:0] <= wdata[7:0];
            if (wstrb[1]) mem[addr][15:8] <= wdata[15:8];
            if (wstrb[2]) mem[addr][23:16] <= wdata[23:16];
            if (wstrb[3]) mem[addr][31:24] <= wdata[31:24];
        end
    end

    assign rdata = enable ? mem[addr] : 32'b0;
endmodule
