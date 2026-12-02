module seven_seg (
    input wire clk,
    input wire resetn,
    input wire enable,
    input wire [15:0] wdata,
    input wire [1:0] wstrb,
    output wire [7:0] SEG,
    output wire [7:0] DIG
);
    reg [7:0] segs[8];

    integer i;
    reg [17:0] clk_counter;

    always @(posedge clk) begin
        if (!resetn) begin
            for (i = 0; i < 8; i = i + 1) begin
                segs[i] <= 8'b0;
            end
        end else if (enable && wstrb[0] && wstrb[1]) begin
            for (i = 0; i < 8; i = i + 1) begin
                if (wdata[8+i]) begin
                    segs[i] <= wdata[7:0];
                end
            end
        end

        clk_counter <= clk_counter + 1;
    end

    assign DIG = ~(1 << clk_counter[17:15]);
    assign SEG = ~(segs[clk_counter[17:15]]);
endmodule

// module seven_seg (
//     input wire clk,
//     input wire resetn,
//     input wire enable,
//     input wire [15:0] wdata,
//     input wire [1:0] wstrb,
//     output wire [31:0] rdata,
//     output reg [7:0] SEG,
//     output reg [7:0] DIG
// );
//     always @(posedge clk) begin
//         if (!resetn) begin
//             SEG <= 8'b11111111;
//         end else if (enable) begin
//             if (wstrb[0]) SEG[7:0] <= wdata[7:0];
//             if (wstrb[1]) DIG[7:0] <= wdata[15:8];
//         end
//     end

//     assign rdata = enable ? {16'b0, DIG, SEG} : 32'b0;
// endmodule
